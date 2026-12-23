#!/bin/sh
# The check before a merge: all tests, and the app starts. It runs on a fresh copy of the last commit, so a file
# that you forgot to commit makes it fail here and not on GitHub.
# Usage: tools/check.sh
set -eu

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SHA="$(git -C "$ROOT" rev-parse HEAD)"
# The copy always has the same path, and the build output stays next to it, so only our own crates build again.
COPY="$ROOT/target/check/src"
export CARGO_TARGET_DIR="$ROOT/target/check/build"

if [ -n "$(git -C "$ROOT" status --porcelain)" ]; then
  echo "check: note: you have uncommitted changes, and this check does not include them" >&2
fi

rm -rf "$COPY"
mkdir -p "$ROOT/target/check"
git clone --quiet --shared --no-checkout "$ROOT" "$COPY"
cd "$COPY"
git checkout --quiet --detach "$SHA"

# --locked: fail when Cargo.lock does not match, instead of changing it in the copy where nobody sees it.
cargo test --workspace --locked
cargo build --locked -p mapper-tray
tools/app/smoke.sh "$CARGO_TARGET_DIR/debug/daw-shortcut-mapper"
echo "check: passed for commit $SHA"
