# Building AnovaCraft from source

AnovaCraft can also be built from source with Rust. You need the Rust toolchain
(install it from <https://rustup.rs>) and a copy of the repository.

```sh
git clone https://github.com/anovacraft/AnovaCraft.git
cd AnovaCraft
cargo run --release -p app-gui
```

The first build takes several minutes; later runs start in seconds.

### A standalone app

To build an application you can keep in your Applications folder or copy to
another computer:

- **macOS:** `./scripts/build-macos-app.sh` writes `AnovaCraft.app` to
  `dist/` (add `universal` for one app that runs on Apple silicon and Intel).
  It is built with whole-program optimization (the `dist` build profile),
  which takes longer than `cargo build --release` but makes the analyses run
  faster. It also builds the web viewer that Publish as web app… needs (see
  [Web build](web-build.md); a few minutes the first time) and
  puts it in the app. It also writes a `.zip` of the app for sharing
  (`AnovaCraft-<version>-macos-universal.zip`). By default the app is not
  signed with a Developer ID, so the first time allow it with Open Anyway
  as described under Downloading the app, or sign it as described below.
- **Windows:** `./scripts/build-windows-exe.sh`, run on macOS or Linux with
  the MinGW-w64 cross compiler, writes `dist/AnovaCraft-windows-x64/` and a
  `.zip` of it (`AnovaCraft-<version>-windows-x64.zip`), with the web viewer
  in its `web-viewer` folder. Copy the folder to a Windows PC and run `AnovaCraft.exe`; no
  installer is needed.

### Signing and notarizing the macOS app

With an Apple Developer account, `build-macos-app.sh` can sign the app with
a Developer ID certificate and have Apple notarize it, so it opens on any Mac
without the Open Anyway step. One-time setup:

1. Create the certificate: Xcode ▸ Settings ▸ Accounts, select the team,
   **Manage Certificates**, **+**, **Developer ID Application**. Check it is
   in the keychain with `security find-identity -v -p codesigning`.
2. Make an app-specific password at <https://account.apple.com> (Sign-In and
   Security ▸ App-Specific Passwords), then store the notary credentials in
   the keychain under a profile name:

   ```sh
   xcrun notarytool store-credentials anovacraft-notary \
     --apple-id <your Apple ID> --team-id <your team ID>
   ```

   It asks for the app-specific password.

Then build with two environment variables:

```sh
ANOVACRAFT_SIGN_IDENTITY="Developer ID Application" \
ANOVACRAFT_NOTARY_PROFILE=anovacraft-notary \
  ./scripts/build-macos-app.sh universal
```

`ANOVACRAFT_SIGN_IDENTITY` names the certificate as `security find-identity`
lists it; "Developer ID Application" is enough when the keychain holds only
one, otherwise give its full name or its SHA-1 hash. The script checks the
certificate and the profile before building, signs the executable with the
hardened runtime and a secure timestamp, sends the app to Apple's notary
service and waits for the verdict (usually a few minutes), staples the ticket
to the app and checks it with Gatekeeper (`spctl`), and only then writes the
`.zip`. If Apple rejects it, the script stops and prints the
`xcrun notarytool log` command that shows why. Leave out
`ANOVACRAFT_NOTARY_PROFILE` to sign without notarizing; leave out both for
the default ad-hoc signature.

A Developer ID certificate carries the account holder's name, which anyone
can read from the signed app (`codesign -dv`). The certificate and
credentials stay in the keychain: never write them into the repository.

### The Mac App Store and TestFlight

`./scripts/archive-macos-app.sh --team <team ID>` builds the store version:
`macos/AnovaCraft.xcodeproj` builds an Apple silicon app (macOS 13 or later;
Intel Macs use the download above) whose small Swift program links the
application, built by `scripts/build-intents-lib.sh`, together with the
Shortcuts actions. It runs in the App Sandbox (it reads and writes only the files you pick,
keeps your recent files through security-scoped bookmarks, and may connect
to the network for web import and databases), and Xcode signs it for the
App Store. Without options it writes a signed installer package to
`dist/macos-store/AnovaCraft.pkg`; with `--upload` it sends the build to App
Store Connect, where it appears under TestFlight once processed.

It needs Xcode signed in to the developer account (Xcode ▸ Settings ▸
Accounts) and an App Store Connect app record for the bundle ID
`com.anovacraft.ipad` with the macOS platform added: the Mac and iPad
versions share one record, so a purchase covers both. Xcode creates the
distribution certificates and the profile the first time. The version
comes from `Cargo.toml` and the build number from the clock; to sign in
with an App Store Connect API key instead, set `ASC_KEY_PATH`, `ASC_KEY_ID`
and `ASC_ISSUER_ID`. The iPad equivalent is `scripts/archive-ios-app.sh`
(see [iPad build](ipad-build.md)).

## Running scripts without the window

Scripts can also run headless, for batch jobs and scheduled reports:

```sh
cargo run --release -p stat-script --bin anovacraft-run -- script.rhai
```

See [Scripting and recording](../manual/src/reference/scripting.md).
