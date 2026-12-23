//! The command line of the AnovaCraft MCP server for AI agents.
//!
//! ```text
//! anovacraft-mcp [--folder DIR | DIR]... [--allow-scripts]
//! anovacraft-mcp connect [--url URL] [--token TOKEN]
//! ```
//!
//! The first form serves the tools over standard input and output with a
//! session of its own. The second relays to the running application's
//! server (Settings ▸ AI agents), found through its discovery file unless
//! `--url` and `--token` (or `ANOVACRAFT_MCP_TOKEN`) are given.
//!
//! Two programs offer it: the `anovacraft-mcp` helper (Windows, Linux, the
//! MCP bundle) and, on the Mac, the application itself started as
//! `AnovaCraft mcp …`, so the Mac app carries one copy of the engine
//! instead of two.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use app_agent::Policy;
use crate::{AgentServer, Discovery, SessionBackend, run_bridge, serve_stdio};

const USAGE: &str = "\
anovacraft-mcp: AnovaCraft tools for AI agents (Model Context Protocol)

Usage:
  anovacraft-mcp [--folder DIR | DIR]... [--allow-scripts]
      Serve over stdio with a session of its own. Files are read and written
      only inside the folders given (default: Documents/AnovaCraft/Agent).
      --allow-scripts (or ANOVACRAFT_MCP_ALLOW_SCRIPTS=true) also offers
      run_script, which runs Rhai code.
  anovacraft-mcp connect [--url URL] [--token TOKEN]
      Relay stdio to the running AnovaCraft application (Settings > AI
      agents). Without --url and --token it reads the file the application
      writes while its server runs; the token can also come from
      ANOVACRAFT_MCP_TOKEN.
  anovacraft-mcp --version | --help

In the Mac App Store version the helper runs in Apple's sandbox: the first
form starts AnovaCraft in the background when needed and works through it,
and AnovaCraft asks once for each folder given before agents may use it,
and once before --allow-scripts lets them run scripts.
";

/// The default folder: Documents/AnovaCraft/Agent in the home folder.
fn default_folder() -> Option<PathBuf> {
    let dir = app_agent::default_folder()?;
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

#[derive(Debug)]
enum Command {
    Serve(Policy),
    /// Sandboxed (Mac App Store): hand the folders to the application and
    /// relay to it.
    Relay { folders: Vec<PathBuf>, allow_scripts: bool },
    Connect { url: Option<String>, token: Option<String> },
    Print(String),
}

/// `folder` as an absolute path (a relative one is in the working
/// directory), so the application it may be handed to reads the same one.
fn absolute(folder: &str) -> Result<PathBuf, String> {
    std::path::absolute(folder).map_err(|e| format!("could not find the folder {folder:?}: {e}"))
}

fn parse(args: &[String], sandboxed: bool) -> Result<Command, String> {
    let mut it = args.iter();
    let value = |flag: &str, it: &mut std::slice::Iter<'_, String>| {
        it.next().cloned().ok_or_else(|| format!("{flag} needs a value"))
    };
    if args.first().map(String::as_str) == Some("connect") {
        it.next();
        let (mut url, mut token) = (None, None);
        while let Some(a) = it.next() {
            match a.as_str() {
                "--url" => url = Some(value("--url", &mut it)?),
                "--token" => token = Some(value("--token", &mut it)?),
                other => return Err(format!("unknown option {other}")),
            }
        }
        return Ok(Command::Connect { url, token: token.or_else(|| std::env::var("ANOVACRAFT_MCP_TOKEN").ok()) });
    }
    let mut policy = Policy {
        allow_scripts: std::env::var("ANOVACRAFT_MCP_ALLOW_SCRIPTS").is_ok_and(|v| v.trim() == "true"),
        ..Policy::default()
    };
    while let Some(a) = it.next() {
        match a.as_str() {
            "--help" | "-h" => return Ok(Command::Print(USAGE.to_owned())),
            "--version" | "-V" => return Ok(Command::Print(format!("anovacraft-mcp {}\n", env!("CARGO_PKG_VERSION")))),
            "--allow-scripts" => policy.allow_scripts = true,
            "--folder" => {
                let folder = value("--folder", &mut it)?;
                if folder.trim().is_empty() {
                    return Err("--folder needs a value".into());
                }
                policy.folders.push(absolute(&folder)?);
            }
            other if other.starts_with('-') => return Err(format!("unknown option {other}")),
            // Folders on their own, as MCP bundle hosts pass a folder list.
            folder if !folder.trim().is_empty() => policy.folders.push(absolute(folder)?),
            _ => {}
        }
    }
    if sandboxed {
        // The sandbox only opens folders the person picked: the application
        // asks for them, and asks before letting the assistant run scripts.
        return Ok(Command::Relay { folders: policy.folders, allow_scripts: policy.allow_scripts });
    }
    if policy.folders.is_empty() {
        policy.folders.extend(default_folder());
    }
    Ok(Command::Serve(policy))
}

/// Run the command line `args` (without the program name); `program` is
/// the name the usage text shows (`anovacraft-mcp`, or `AnovaCraft mcp`
/// when the Mac application serves).
pub fn run(args: &[String], program: &str) -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("{program}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let usage = USAGE.replace("anovacraft-mcp", program);
    runtime.block_on(run_async(args, program, &usage))
}

async fn run_async(args: &[String], program: &str, usage: &str) -> ExitCode {
    let result = match parse(args, crate::sandbox::sandboxed()) {
        Err(e) => {
            eprintln!("{program}: {e}\n\n{usage}");
            return ExitCode::from(2);
        }
        Ok(Command::Print(text)) => {
            print!("{}", if text == USAGE { usage } else { &text });
            return ExitCode::SUCCESS;
        }
        Ok(Command::Relay { folders, allow_scripts }) => crate::sandbox::relay_to_app(folders, allow_scripts).await,
        Ok(Command::Serve(policy)) => serve_stdio(AgentServer::new(Arc::new(SessionBackend::new(policy)))).await,
        // In the sandbox, `connect` without a URL works as the first form
        // with no folders: it starts AnovaCraft when needed.
        Ok(Command::Connect { url: None, token: None }) if crate::sandbox::sandboxed() => {
            crate::sandbox::relay_to_app(Vec::new(), false).await
        }
        Ok(Command::Connect { url, token }) => {
            let found = Discovery::read();
            let url = url.or_else(|| found.as_ref().map(|d| d.url.clone()));
            let token = token.or_else(|| found.as_ref().map(|d| d.token.clone()));
            match (url, token) {
                (Some(url), Some(token)) => run_bridge(&url, &token).await,
                _ => Err("AnovaCraft's agent server is not running: turn it on in Settings > AI agents, \
or pass --url and --token"
                    .into()),
            }
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{program}: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn folders_serve_here_or_go_to_the_app_in_the_sandbox() {
        let given = args(&["--folder", "/data/a", "/data/b", "--allow-scripts"]);
        // "/data/a" is absolute on Unix; on Windows it is rooted on the
        // current drive and becomes C:\data\a (or the like).
        let expected = ["/data/a", "/data/b"].map(|f| std::path::absolute(f).unwrap());
        match parse(&given, false) {
            Ok(Command::Serve(policy)) => {
                assert_eq!(policy.folders, expected);
                assert!(policy.allow_scripts);
            }
            other => panic!("serves itself outside the sandbox: {other:?}"),
        }
        match parse(&given, true) {
            Ok(Command::Relay { folders, allow_scripts }) => {
                assert_eq!(folders, expected);
                assert!(allow_scripts, "passed on for the app to ask about");
            }
            other => panic!("relays in the sandbox: {other:?}"),
        }
        // Relative folders are the ones in the working directory, for the
        // application too; an empty one is refused.
        let here = std::env::current_dir().unwrap();
        for sandboxed in [false, true] {
            let folders = match parse(&args(&["--folder", ".", "data"]), sandboxed).unwrap() {
                Command::Serve(policy) => policy.folders,
                Command::Relay { folders, .. } => folders,
                other => panic!("{other:?}"),
            };
            assert_eq!(folders, [here.clone(), here.join("data")]);
        }
        assert!(parse(&args(&["--folder", ""]), false).is_err());
        assert!(matches!(parse(&args(&["connect"]), true), Ok(Command::Connect { .. })));
    }
}
