# Permission spike (does a grant survive a rebuild?)

Question: the app is ad-hoc signed, so every build has a different signature. Does macOS keep the Accessibility and Input Monitoring grants after a rebuild, or must testers grant them again after every update?

## How to run it (the user runs the app)

1. `tools/app/bundle.sh <some-folder>` builds `DAW Shortcuts Mapper.app`.
2. Open the app (right-click, Open). Grant Accessibility and Input Monitoring for "DAW Shortcuts Mapper" in System Settings, then open the app again.
3. Check that a mapped key works in a DAW.
4. Change the version in `crates/mapper-tray/Cargo.toml` (for example 0.1.1), rebuild into the same folder, open the new app.
5. Does the key still work? Do System Settings still show the app as allowed?

## Result

**Confirmed on 2026-12-19: the grants are lost.** After every rebuild the owner had to add the app to Accessibility again. Cause: an ad-hoc signature identifies the app only by a hash of its contents (`codesign -dr -` shows `designated => cdhash H"..."`), and every build has a new hash.

What the app does today: the setup page detects missing permissions at every start and explains how to remove the old entry and grant again.

Fix, set up on 2026-12-20 (see `docs/signing.md`; confirmed by the owner on 2026-12-20: grants survive a rebuild signed with the certificate): sign every build with one stable self-signed code-signing certificate. The app's identity then becomes its bundle id plus that certificate, which does not change between builds, so grants should survive updates. It needs the certificate in the keychain for local builds (`tools/app/bundle.sh` uses it when present) and, for releases, as a GitHub secret. Switching costs everyone one more re-grant, so do it before the first tag. If the certificate is lost, testers re-grant once more. Gatekeeper still warns, because the app is not notarized.
