# Signing the app

The app has no Apple Developer ID, so it is not notarized (Gatekeeper warns once; right-click, Open). What we control is how the app identifies itself to macOS, because Accessibility and Input Monitoring grants are tied to that identity.

- **Ad-hoc signature** (`codesign -s -`): the identity is a hash of the build (`cdhash`). Every build is a new app to macOS, so the grants are lost on every update. This is what you get without the certificate below.
- **Self-signed certificate "DAW Shortcuts Mapper Beta"**: the identity is "this bundle id, signed by this certificate" (`identifier "io.github.federico-pepe.daw-shortcut-mapper" and certificate leaf = H"..."`). It does not change between builds, so grants should survive updates. Switching from ad-hoc to the certificate costs one re-grant.

`tools/app/bundle.sh` uses the certificate when it is in the keychain (override the name with `SIGN_IDENTITY`) and otherwise falls back to ad-hoc with a warning. It prints the designated requirement so you can see which one you got.

## One-time setup (the owner)

1. Keychain Access, Certificate Assistant, Create a Certificate: name `DAW Shortcuts Mapper Beta`, identity type Self Signed Root, certificate type Code Signing. (macOS lists it as "not trusted"; signing works anyway.)
2. For releases: right-click the certificate in Keychain Access, Export, `.p12` with a strong password (the certificate with its private key).
3. Add two repository secrets, either in Settings, Secrets and variables, Actions, or with the personal account `federico-pepe`:
   - `base64 -i cert.p12 | gh secret set SIGNING_CERT_P12 --repo federico-pepe/shortcut-mapper`
   - `gh secret set SIGNING_CERT_PASSWORD --repo federico-pepe/shortcut-mapper`
4. Delete the `.p12` file. Keep one backup (with its password) somewhere safe. **Never commit it.** If the certificate is lost, a new one has a new identity and every tester re-grants once.

`release.yml` imports the certificate into a temporary keychain from those secrets, only on a pushed `v*` tag. `ci.yml` (pull requests) never sees them. Without the secrets the release is ad-hoc signed.

## Check that it works

Build with `tools/app/bundle.sh <folder>`, grant both permissions, rebuild into the same folder (change nothing, or bump the version), open the new app: keys should still work without granting again. Status: the certificate signs correctly (designated requirement checked); that the grants survive a rebuild is still to be confirmed by the owner. Record the result in `docs/beta-spike.md`.
