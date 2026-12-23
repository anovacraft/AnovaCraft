#!/usr/bin/env bash
# Build the Windows validation kit: every engine test program, the app
# executable (AnovaCraft.exe, built exactly as scripts/build-windows-exe.sh
# ships it; the black-box suite runs inside it with --run-script) and the data
# they read, cross-compiled for 64-bit Windows,
# with validation/windows/run-validation.ps1 to run them on a Windows PC that
# has no Rust (Python 3 is needed for the audit and the summary).
#
#   git worktree add --detach /AnovaCraftValidation HEAD
#   cd /AnovaCraftValidation && ./scripts/build-windows-validation-kit.sh
#
# The test programs find their data through paths fixed when they are
# compiled (env!("CARGO_MANIFEST_DIR"), CARGO_BIN_EXE_*), so the checkout
# must be at /AnovaCraftValidation: on Windows the same paths then point to
# \AnovaCraftValidation on the drive the kit is extracted to.
# Needs the MinGW-w64 cross compiler (apt-get install gcc-mingw-w64-x86-64
# g++-mingw-w64-x86-64) and `rustup target add x86_64-pc-windows-gnu`.
# Writes dist/AnovaCraft-<version>-windows-validation-kit.zip.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$(pwd -P)
if [[ "$root" != /AnovaCraftValidation ]]; then
    echo "Run this from a checkout at /AnovaCraftValidation (it is at $root):" >&2
    echo "  git worktree add --detach /AnovaCraftValidation HEAD" >&2
    exit 1
fi
TARGET=x86_64-pc-windows-gnu
gcc=x86_64-w64-mingw32-gcc-posix
command -v "$gcc" > /dev/null || gcc=x86_64-w64-mingw32-gcc
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$gcc
export CC_x86_64_pc_windows_gnu=$gcc
export CXX_x86_64_pc_windows_gnu=${gcc/gcc/g++}
export CARGO_TARGET_DIR=$root/target
export CARGO_PROFILE_RELEASE_DEBUG=0
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
commit=$(git rev-parse --short HEAD)
rustc_version=$(rustc --version)

# The shipped profile (dist, as scripts/build-windows-exe.sh builds the app):
# the same tests run-all.sh runs (the workspace without the GUI); the JSON
# lists each test program and its package.
cargo test --profile dist --workspace --exclude app-gui --target "$TARGET" --no-run --message-format=json > target/kit-tests.json
# The app exactly as shipped: dist profile without the symbol table.
CARGO_PROFILE_DIST_STRIP=symbols cargo build --profile dist -p app-gui -p app-mcp --target "$TARGET"

kit=dist/AnovaCraftValidation
rm -rf "$kit"
mkdir -p "$kit"
# Sources and test data (the manuals' pictures and the app's assets are not needed).
git archive HEAD | tar -x -C "$kit" --exclude='docs/manual/src/images' --exclude='docs/guide/src/images' \
    --exclude='crates/app-gui/assets' --exclude='dist'
python3 -I - "$root" "$kit" target/kit-tests.json <<'PY'
import json, os, shutil, subprocess, sys
root, kit, listing = sys.argv[1:]
meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--no-deps"],
                                 capture_output=True, text=True, check=True).stdout)
packages = {p["id"]: p for p in meta["packages"]}
tests, programs = [], set()
for line in open(listing, encoding="utf-8"):
    m = json.loads(line)
    if m.get("reason") != "compiler-artifact" or not m.get("executable"):
        continue
    rel = os.path.relpath(m["executable"], root)
    programs.add(rel)
    if not m["profile"]["test"]:
        continue  # a binary such as anovacraft-mcp.exe that a test starts
    p = packages[m["package_id"]]
    tests.append({"package": p["name"], "name": m["target"]["name"], "kind": m["target"]["kind"][0],
                  "exe": rel.replace("/", "\\"),
                  "cwd": os.path.relpath(os.path.dirname(p["manifest_path"]), root).replace("/", "\\")})
for rel in programs:
    dest = os.path.join(kit, rel)
    os.makedirs(os.path.dirname(dest), exist_ok=True)
    shutil.copy2(os.path.join(root, rel), dest)
tests.sort(key=lambda t: (t["package"], t["kind"] != "lib", t["name"]))
with open(os.path.join(kit, "tests.json"), "w", encoding="utf-8") as f:
    json.dump(tests, f, indent=1)
print(f"{len(tests)} test programs, {len(programs) - len(tests)} other programs")
PY
# The app executable the black-box stage runs (the same file as the released
# AnovaCraft.exe; run-validation.ps1 records its SHA-256).
cp "${CARGO_TARGET_DIR:-target}/$TARGET/dist/app-gui.exe" "$kit/AnovaCraft.exe"
# MinGW runtime libraries the programs link to, beside each program.
for dll in libgcc_s_seh-1.dll libwinpthread-1.dll libstdc++-6.dll; do
    if find "$kit/target" -name '*.exe' -exec x86_64-w64-mingw32-objdump -p {} \; 2>/dev/null | grep -q "DLL Name: $dll"; then
        src=$("$gcc" -print-file-name="$dll")
        for d in $(find "$kit/target" -name '*.exe' -exec dirname {} \; | sort -u); do cp "$src" "$d/"; done
    fi
done
# Symbol tables are a quarter of each program and nothing on the test machine reads them.
find "$kit/target" -name '*.exe' -exec x86_64-w64-mingw32-strip {} +
cat > "$kit/build-info.json" <<JSON
{"version": "$version", "commit": "$commit", "rustc": "$rustc_version", "target": "$TARGET"}
JSON
cp validation/windows/run-validation.ps1 validation/windows/run-validation.cmd validation/windows/run-validation-after-tests.cmd validation/windows/README.txt "$kit/"
# Zips of at most KIT_PART_MB (default 200) MB each, all extracting into the
# same AnovaCraftValidation folder, so each fits where large files are refused.
rm -f dist/AnovaCraft-"$version"-windows-validation-kit*.zip
python3 -I - "$version" "${KIT_PART_MB:-200}" <<'PY'
import os, sys, zipfile
version, limit = sys.argv[1], int(sys.argv[2]) * 1024 * 1024
os.chdir("dist")
files = []
for d, _, names in os.walk("AnovaCraftValidation"):
    files += [os.path.join(d, n) for n in names]
# The scripts and small files first, so part 1 holds everything but programs.
files.sort(key=lambda f: (f.endswith((".exe", ".dll")), f))
parts, current = [], None
for f in files:
    if current is None or current.fp.tell() > limit - os.path.getsize(f) // 2:
        if current: current.close()
        parts.append(f"kit-{len(parts) + 1}.zip.tmp")
        current = zipfile.ZipFile(parts[-1], "w", zipfile.ZIP_DEFLATED, compresslevel=6)
    current.write(f)
current.close()
for i, p in enumerate(parts, 1):
    os.rename(p, f"AnovaCraft-{version}-windows-validation-kit-part{i}-of-{len(parts)}.zip")
PY
ls -lh dist/AnovaCraft-"$version"-windows-validation-kit*.zip
