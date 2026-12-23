//! `anovacraft-mcp`: the AnovaCraft MCP server for AI agents, a separate
//! program for Windows, Linux and the MCP bundle. See [`app_mcp::cli`] for
//! its command line; the Mac application serves the same way when started
//! as `AnovaCraft mcp …`.

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    app_mcp::cli::run(&args, "anovacraft-mcp")
}
