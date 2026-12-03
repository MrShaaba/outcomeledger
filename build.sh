#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p .artifacts
if command -v rustc >/dev/null 2>&1; then compiler=rustc
elif [ -x ../.toolchains/cargo/bin/rustc ]; then
 export CARGO_HOME="$(cd ../.toolchains/cargo && pwd)"
 export RUSTUP_HOME="$(cd ../.toolchains/rustup && pwd)"
 compiler=../.toolchains/cargo/bin/rustc
else echo 'Rust compiler required. Install or prepackage a compiler for the target platform.' >&2; exit 1; fi
"$compiler" --edition=2021 -O src/main.rs -o .artifacts/outcome-engine
"$compiler" --edition=2021 --test src/main.rs -o .artifacts/engine-tests
.artifacts/engine-tests
