#!/bin/sh
# The backup for release.yml: build, check and publish a release on this Mac when GitHub has no free Mac.
# It works on a fresh copy of the tag, does the steps of release.yml, and removes the folder paths of this Mac
# (which include the user name) from the app.
# Usage: tools/app/release.sh <tag>             build and check only, nothing leaves this Mac
#        tools/app/release.sh <tag> --publish   also publish it on GitHub as a pre-release
set -eu
REPO="federico-pepe/shortcut-mapper"
OWNER="federico-pepe"
fail() { echo "release: $*" >&2; exit 1; }

TAG="${1:-}"
[ -n "$TAG" ] || fail "usage: release.sh <tag> [--publish]"
PUBLISH=no
case "${2:-}" in
  "") ;;
  --publish) PUBLISH=yes ;;
  *) fail "unknown option $2" ;;
esac

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
WORK="$ROOT/target/release-local"
COPY="$WORK/src"
OUT="$WORK/out"
APP="$OUT/DAW Shortcuts Mapper.app"
BIN="$APP/Contents/MacOS/daw-shortcut-mapper"
ZIP="$OUT/DAW-Shortcuts-Mapper-${TAG#v}.zip"

# The quick checks come first, so that a mistake does not cost a whole build.
SHA="$(git -C "$ROOT" rev-parse --verify --quiet "refs/tags/$TAG^{commit}")" || fail "there is no tag $TAG here"
VERSION="$(git -C "$ROOT" show "$SHA:crates/mapper-tray/Cargo.toml" | sed -n 's/^version = "\(.*\)"$/\1/p' | head -1)"
[ "$TAG" = "v$VERSION" ] || fail "tag $TAG does not match the app version v$VERSION"
git -C "$ROOT" cat-file -e "$SHA:docs/releases/$TAG.md" 2>/dev/null || fail "docs/releases/$TAG.md is missing in the tag"
security find-identity -p codesigning | grep -qF "\"${SIGN_IDENTITY:-DAW Shortcuts Mapper Beta}\"" ||
  fail "the signing certificate is not in the keychain (docs/signing.md)"

can_publish() {
  [ "$(gh api user -q .login)" = "$OWNER" ] || fail "gh must use the account $OWNER"
  # An annotated tag has a second line, ending in ^{}, with the commit.
  REMOTE="$(git ls-remote "https://github.com/$REPO.git" "refs/tags/$TAG" "refs/tags/$TAG^{}" | tail -1 | cut -f1)"
  [ "$REMOTE" = "$SHA" ] || fail "tag $TAG on GitHub is missing or names another commit"
  RELEASES="$(gh release list --repo "$REPO" --limit 100 --json tagName -q '.[].tagName')" || fail "cannot read the releases"
  ! echo "$RELEASES" | grep -qxF "$TAG" || fail "$TAG is already published"
  RUNS="$(gh run list --repo "$REPO" --workflow release.yml --branch "$TAG" --json status -q '.[].status')" || fail "cannot read the release runs"
  ! echo "$RUNS" | grep -qvE '^(completed)?$' || fail "a release run for $TAG is still active on GitHub: wait for it or cancel it"
}
[ "$PUBLISH" = no ] || can_publish

rm -rf "$COPY" "$OUT"
mkdir -p "$WORK/build" "$OUT"
git clone --quiet --shared --no-checkout "$ROOT" "$COPY"
cd "$COPY"
git checkout --quiet --detach "$SHA"
ln -s "$WORK/build" target  # keeps the build output for the next time

CARGO_TARGET_DIR="$ROOT/target/check/build" cargo test --workspace --locked
(
  unset CARGO_TARGET_DIR
  RUSTFLAGS="--remap-path-prefix=$HOME=/build --remap-path-prefix=$COPY=/src"
  export RUSTFLAGS
  tools/app/bundle.sh "$OUT"
)

[ -f "$ZIP" ] || fail "the build did not make $ZIP"
codesign --verify --strict "$APP" || fail "the signature is not valid"
codesign -dr - "$APP" 2>&1 | grep -q "certificate leaf" || fail "the app is ad-hoc signed: testers would lose their permissions"
for arch in arm64 x86_64; do
  lipo "$BIN" -verify_arch "$arch" || fail "the app has no $arch part"
done
! grep -rqF "$HOME" "$APP" || fail "the app contains folder paths of this Mac"
[ -z "$(git status --porcelain --untracked-files=no)" ] || fail "the build changed a file of the tag"
tools/app/smoke.sh "$BIN"
echo "release: $TAG is built and checked (commit $SHA)"

if [ "$PUBLISH" = no ]; then
  echo "release: not published. The zip is $ZIP"
  exit 0
fi

can_publish  # again: the build took minutes, and GitHub may have started or published in the meantime
gh release create "$TAG" "$ZIP" --repo "$REPO" --verify-tag --prerelease \
  --notes-file "docs/releases/$TAG.md" --title "DAW Shortcuts Mapper $TAG"
mkdir "$OUT/download"
gh release download "$TAG" --repo "$REPO" --dir "$OUT/download"
cmp "$ZIP" "$OUT/download/$(basename "$ZIP")" || fail "the published file differs from the one built here"
rm -rf "$OUT"
echo "release: published $TAG. Do not start the failed run for this tag again on GitHub."
