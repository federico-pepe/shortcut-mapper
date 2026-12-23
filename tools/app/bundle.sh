#!/bin/sh
# Build "DAW Shortcuts Mapper.app" (universal, ad-hoc signed) and a zip next to it.
# Usage: tools/app/bundle.sh <out-dir>
# Signing: with the self-signed certificate "$SIGN_IDENTITY" (default "DAW Shortcuts Mapper Beta") in the keychain,
# the app keeps one identity across builds, so macOS keeps its Accessibility and Input Monitoring grants.
# Without it the app is ad-hoc signed and every build needs the permissions again (docs/beta-spike.md).
set -eu
OUT="${1:?usage: bundle.sh <out-dir>}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

VERSION="$(cargo metadata --no-deps --format-version 1 |
  python3 -I -c 'import json,sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"]=="mapper-tray"))')"

# macOS wants a plain x.y.z in the bundle; the full version ("0.1.0-beta") stays in the zip name and the app's menu.
PLIST_VERSION="${VERSION%%-*}"

for target in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release -p mapper-tray --target "$target"
done

APP="$OUT/DAW Shortcuts Mapper.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create \
  "target/aarch64-apple-darwin/release/daw-shortcut-mapper" \
  "target/x86_64-apple-darwin/release/daw-shortcut-mapper" \
  -output "$APP/Contents/MacOS/daw-shortcut-mapper"
# The app icon: a 1024x1024 PNG, scaled into every size macOS asks for, then packed into an .icns.
ICONSET="$(mktemp -d)/AppIcon.iconset"
mkdir -p "$ICONSET"
for size in 16 32 128 256 512; do
  sips -z $size $size assets/icons/app-icon-1024.png --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
  sips -z $((size * 2)) $((size * 2)) assets/icons/app-icon-1024.png --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf "$(dirname "$ICONSET")"
cp LICENSE NOTICE "$APP/Contents/Resources/"  # the licenses ask that every copy has them
sed "s/@VERSION@/$PLIST_VERSION/g" tools/app/Info.plist.in > "$APP/Contents/Info.plist"
IDENTITY="${SIGN_IDENTITY:-DAW Shortcuts Mapper Beta}"
if security find-identity -p codesigning 2>/dev/null | grep -qF "\"$IDENTITY\""; then
  codesign --force --deep -s "$IDENTITY" "$APP"
  echo "signed with: $IDENTITY"
else
  codesign --force --deep -s - "$APP"
  echo "WARNING: certificate \"$IDENTITY\" not found; ad-hoc signed (testers must grant permissions again after each update)"
fi
codesign -dr - "$APP" 2>&1 | grep designated || true

(cd "$OUT" && rm -f "DAW-Shortcuts-Mapper-$VERSION.zip" && ditto -c -k --keepParent "DAW Shortcuts Mapper.app" "DAW-Shortcuts-Mapper-$VERSION.zip")
echo "built: $APP"
echo "zip:   $OUT/DAW-Shortcuts-Mapper-$VERSION.zip"
