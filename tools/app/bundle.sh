#!/bin/sh
# Build "DAW Shortcut Mapper.app" (universal, ad-hoc signed) and a zip next to it.
# Usage: tools/app/bundle.sh <out-dir>
set -eu
OUT="${1:?usage: bundle.sh <out-dir>}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

VERSION="$(cargo metadata --no-deps --format-version 1 |
  python3 -I -c 'import json,sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"]=="mapper-tray"))')"

for target in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release -p mapper-tray --target "$target"
done

APP="$OUT/DAW Shortcut Mapper.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create \
  "target/aarch64-apple-darwin/release/daw-shortcut-mapper" \
  "target/x86_64-apple-darwin/release/daw-shortcut-mapper" \
  -output "$APP/Contents/MacOS/daw-shortcut-mapper"
sed "s/@VERSION@/$VERSION/g" tools/app/Info.plist.in > "$APP/Contents/Info.plist"
codesign --force --deep -s - "$APP"

(cd "$OUT" && rm -f "DAW-Shortcut-Mapper-$VERSION.zip" && ditto -c -k --keepParent "DAW Shortcut Mapper.app" "DAW-Shortcut-Mapper-$VERSION.zip")
echo "built: $APP"
echo "zip:   $OUT/DAW-Shortcut-Mapper-$VERSION.zip"
