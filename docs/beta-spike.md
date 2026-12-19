# Permission spike (does a grant survive a rebuild?)

Question: the app is ad-hoc signed, so every build has a different signature. Does macOS keep the Accessibility and Input Monitoring grants after a rebuild, or must testers grant them again after every update?

## How to run it (the user runs the app)

1. `tools/app/bundle.sh <some-folder>` builds `DAW Shortcuts Mapper.app`.
2. Open the app (right-click, Open). Grant Accessibility and Input Monitoring for "DAW Shortcuts Mapper" in System Settings, then open the app again.
3. Check that a mapped key works in a DAW.
4. Change the version in `crates/mapper-tray/Cargo.toml` (for example 0.1.1), rebuild into the same folder, open the new app.
5. Does the key still work? Do System Settings still show the app as allowed?

## Result

Pending. Version 1 plan if the grants are lost: the setup page detects missing permissions at every start and explains how to remove the old entry and grant again.
