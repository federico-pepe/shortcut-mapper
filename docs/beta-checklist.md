# Beta checklist

For the person who builds the app and for testers. Tick each line. Write what you saw when something is different.

Build the app yourself with `tools/app/bundle.sh <folder>`, or download it from the [Releases page](https://github.com/federico-pepe/shortcut-mapper/releases).

## Install

- [ ] Download the `.zip`, open it, move **DAW Shortcuts Mapper** to Applications.
- [ ] If an older copy named "DAW Shortcut Mapper" (no s) is installed, delete it first and remove its Accessibility and Input Monitoring entries.
- [ ] Right-click the app and choose **Open**, then **Open** again. (macOS warns because the app is not signed by Apple. If there is no Open button, run `xattr -dr com.apple.quarantine "/Applications/DAW Shortcuts Mapper.app"` in Terminal.)
- [ ] A small icon appears in the menu bar and the setup window opens.

## Setup (first run)

- [ ] The permissions step shows Accessibility and Input Monitoring as not allowed.
- [ ] **Open System Settings** opens the right pane for each one. Turn the app on in both.
- [ ] The step updates by itself when you allow a permission. If it does not, **Restart the app** fixes it. Write down which one you needed.
- [ ] **Continue** works once both are allowed.
- [ ] Choose your main DAW, then choose keys: your DAW's own, another DAW's, or empty. **Finish** shows the "You're set" page.

## Editor

- [ ] The menu bar item **Edit shortcuts…** opens the window. Closing the window does not quit the app.
- [ ] The list shows **Common** actions first, then every other action in groups.
- [ ] Search finds an action by name ("split"), by group ("transport") and by key ("cmd+z").
- [ ] **Change** on "Split" then pressing a new key (for example Ctrl+Option+Shift+K) shows the new key at once.
- [ ] Press a key in your DAW: the new key works there without restarting the app.
- [ ] Pressing a key that another action uses shows which action, and **Use it here and remove it from…** works.
- [ ] **Reset** brings back the DAW's key. **Remove** leaves the action with no key.
- [ ] The tabs have icons, and the window follows macOS light and dark mode (switch it in System Settings > Appearance while the window is open).
- [ ] Action ids such as `transport.play_stop` are hidden. **Settings > Advanced mode** shows them again, and the choice stays after restarting the app.
- [ ] **Load Preset** drop-down: pick Reaper. The keys you press are now Reaper's own. Change one key: the label becomes "My preset (based on Reaper)".
- [ ] With changes made, pick a DAW in **Load Preset**: the page asks first, then reloads that DAW's original keys. `usermap.backup.json` in the config folder holds your old keys.
- [ ] "Hide actions this DAW doesn't have" removes the rows that say "not available" (also when searching).
- [ ] The drop-down "Show Reaper / Live / Logic Pro" changes the text under each action (the key that DAW receives, or "not available").
- [ ] Pressing Cmd+W, Cmd+Q or Cmd+C while recording a key: write down what happened (the window may not receive these).
- [ ] Pasting with Cmd+V in the search box: write down whether it works.

## Menu and notices

- [ ] Press a key whose action the DAW in front does not have: the key does nothing and a short note appears next to the menu bar icon for about ten seconds. The same note is in the editor under **Activity**, with the date and time. **Clear all** empties the list and the log file.
- [ ] Tab, Enter, Esc and the arrow keys still work in the DAW in front.
- [ ] **Settings** > "Let the DAW in front handle the key" makes those keys reach the DAW.
- [ ] **Copy diagnostic info** puts text on the clipboard. It has the version, macOS version and permissions, and no list of your keys.
- [ ] **Send feedback** and **Check for updates** open the right GitHub pages.
- [ ] **Paused** stops the remapping, and **Enabled** turns it back on.

## Your own Reaper keys

- [ ] In Reaper, bind a key to a function that has no default key (for example "Options: Toggle metronome"). Within a few seconds the editor shows that function with "(your own key in Reaper)" when you choose Show Reaper.
- [ ] With Live's keys, pressing Live's key for that function in Reaper now does it. Before, the key did nothing and a note appeared.
- [ ] A key you moved from one of Reaper's own defaults is NOT used (the editor keeps Reaper's default).

## Feedback

- [ ] **Send feedback** opens GitHub's issue chooser with the two forms (something does not work, an idea). The bug form asks for the diagnostic info.

## Permissions

- [ ] Turn one permission off in System Settings while the app runs. The app tells you and does not crash.
- [ ] Quit and open the app with a permission off: the setup window opens on the permissions step.
- [ ] After installing a newer version over an old one: write down whether macOS still shows the app as allowed and whether keys work.

## Two DAWs (if you have them)

- [ ] Change one key. It follows you from one DAW to the other.
- [ ] A key that only one DAW has is ignored in the other, with a note.

## What to put in an issue

Open **Send feedback** in the menu, then paste what **Copy diagnostic info** gave you, what you did, what you expected and what happened.
