# Beta checklist

For the person who builds the app and for testers. Tick each line. Write what you saw when something is different.

Build the app yourself with `tools/app/bundle.sh <folder>`, or download it from the [Releases page](https://github.com/federico-pepe/shortcut-mapper/releases).

## New in this version (0.1.5-beta)

Everything in this version that automatic tests cannot prove. Do these first.

- [ ] Install this version over 0.1.4-beta. Your keys and saved presets are still there, and the keys work without allowing the permissions again.
- [ ] **Load Preset** and the **Preset** menu show Reason, after Reaper.

Reason 14 (its keys come from the manual, and nothing is checked in the real app):

- [ ] Run **Copy diagnostic info** while Reason is in front. It must show the front DAW as `reason`. If it does not, write down the id you see (`mdls -name kMDItemCFBundleIdentifier -r "/Applications/Reason 14.app"` in Terminal, with the name of your app).
- [ ] With Live's keys: Space plays, F9 records, O turns the metronome on and off, Cmd+4 turns snap on and off, and Cmd+Option+M shows the Main Mixer.
- [ ] With Live's keys: Cmd+E splits the selected clip at the song position, Cmd+U quantizes, Cmd+D duplicates, and Cmd and + zooms in.
- [ ] With Live's keys: Cmd+S saves, Cmd+Z undoes, Cmd+Shift+Z redoes, and Cmd+Q quits.
- [ ] With Logic's keys, Cmd+Shift+period moves the loop to the right by its own length. The manual gives the down arrow for right, so write down the direction.
- [ ] With Reason's keys and another DAW in front: Option+X splits, C turns the metronome on and off, L turns the loop on and off, and H and G zoom.
- [ ] In Reason, press Cmd and + with Shift, if your layout needs it. Write down whether it zooms in.
- [ ] Reason 13 or 12, if you have it: write down which keys do something else, and the front DAW in **Copy diagnostic info**.

## From 0.1.4-beta

- [ ] With Reaper's keys and another DAW in front, Cmd+Tab and Cmd+Shift+Tab switch apps.
- [ ] The DAWs in **Load Preset** and in the **Preset** menu are in alphabetical order: Ableton Live, Bitwig Studio, Cubase, Fender Studio Pro, FL Studio, Logic Pro, Pro Tools, Reaper, Reason.
- [ ] Install this version over 0.1.3-beta. Your keys and saved presets are still there, and the keys work without allowing the permissions again.
- [ ] **Send feedback**, then the form for something that does not work: the list of DAWs has all nine.

Fender Studio Pro, FL Studio and Bitwig Studio (the keys of Studio Pro and FL Studio come from the manuals, and Bitwig's come from the app. In Bitwig 6 the owner tried the common keys with Live's keys on 2026-12-23, and they work). For each one that you have:

- [ ] Run **Copy diagnostic info** while the DAW is in front. It must show `studio-pro`, `fl-studio` or `bitwig`. If it does not, write down the id you see (`mdls -name kMDItemCFBundleIdentifier -r "/Applications/<name>.app"` in Terminal).
- [ ] With Live's keys: Space plays, Cmd+D duplicates, Cmd+Option+M shows the mixer, and Cmd+4 turns snap on and off.
- [ ] With Live's keys: Cmd+S saves, Cmd+Z undoes three times in a row, and Cmd+Q quits. The manual of FL Studio does not list Cmd+Q.
- [ ] With the DAW's own keys and Live in front: play, duplicate and the mixer key work.
- [ ] FL Studio: with "Typing keyboard to piano keyboard" on, write down which single-letter keys still work as shortcuts.
- [ ] FL Studio: with Live's keys, Cmd+E slices the clip at the cursor. The app sends Enter of the keypad, because the manual says Insert.
- [ ] Bitwig 6: with Live's keys, Cmd+1 makes the grid narrower and Cmd+2 wider, S solos the track, O turns the metronome on and off, Cmd+U quantizes and F9 records.
- [ ] Bitwig 6: with Live's keys, Cmd+Shift+T adds an instrument track, and Cmd+T an audio track (Bitwig has them the other way round).
- [ ] Bitwig 6: with Live's keys, Cmd+E in the arranger splits, and Cmd and + zooms in. On a US layout Cmd and + can do nothing: write it down.
- [ ] Bitwig 5, if you have it: write down which keys do something else.

## From 0.1.3-beta

- [ ] With an older build installed, the menu bar icon gets a dot in its corner about five seconds after launch. No text appears in the menu bar. In the menu, "Update available: v…" is orange and opens the Releases page. Look at the icon with a light and a dark menu bar.
- [ ] Press a key whose action the DAW in front does not have. Nothing appears in the menu bar. The note is in the editor under **Activity**.
- [ ] The menu bar item **Preset** lists your presets, then each DAW and "Empty (no keys)". Choose Reaper, then Ableton Live: the keys change at once in the DAW, and the check mark is on the right line. Choose the line that has the check mark: it stays checked.
- [ ] Change a key with no saved preset active, then choose a DAW in the **Preset** menu. The editor opens and asks first, in a light red box over the full width. **Cancel** keeps your keys.
- [ ] In the editor, **Shortcuts** is on the left, and **Activity** and **Settings** are on the right. **Load Preset** is on its own line, also when a saved preset is active and **Rename** and **Delete** show next to it. Make the window narrow and wide: nothing overlaps.
- [ ] **Activity** uses the full width of the window.
- [ ] **Settings** shows an About section above the version. **Author on GitHub**, **Source code** and **Licenses** open the right pages.

Cubase 16 (its keys come from the manual, and nothing is checked in the real app):

- [ ] Run **Copy diagnostic info** while Cubase is in front. It must show the front DAW as `cubase`. If it does not, write down the id you see (`mdls -name kMDItemCFBundleIdentifier -r "/Applications/Cubase 16.app"` in Terminal).
- [ ] With Live's keys: Space plays, Cmd+E splits at the cursor, S solos the track, Cmd+4 turns snap on and off, and Cmd+Option+M shows the MixConsole.
- [ ] With Live's keys, also on a MacBook without a keypad: F9 records, Cmd+L turns Cycle on and off, and Home goes to the start of the project.
- [ ] With Cubase's keys, a keyboard with a keypad and Live in front: `*` on the keypad records and `/` turns the loop on and off.
- [ ] With Cubase's keys and Live in front, click the tempo and type `120.5` on the keypad. Write down what happens: `.` on the keypad is Cubase's Go to Project Start.
- [ ] With Cubase's keys and another DAW in front: Option+X splits, C turns the metronome on and off, and H and G zoom.
- [ ] Press the number keys 1 to 9 and Shift+1 to Shift+9 with Cubase's keys, on your keyboard layout. Write down the layout if a key does nothing.
- [ ] In Cubase, write down which keys the menu shows for Settings, Hide Cubase and Minimize. The manual does not list them.

## From 0.1.2-beta

Also not tested by everyone yet. The full list of joined shortcuts is in [the review](reviews/2026-12-23-action-matches.md).

Shortcuts from one DAW to another (choose the first DAW's keys in **Load Preset**, then press the key with the second DAW in front):

- [ ] Live to Reaper: make a time selection over some items, then press Cmd+J. The items become one item. Without a time selection nothing happens.
- [ ] Live to Reaper: make a time selection where two items meet, then press Cmd+Option+F. Reaper makes a crossfade.
- [ ] Live to Reaper: Z zooms to the time selection, and W shows the whole project.
- [ ] Live to Pro Tools: Cmd+Shift+R opens Bounce Mix.
- [ ] Live to Logic: Cmd+Option+3 shows and hides the Piano Roll. Cmd+Shift+R opens Bounce.
- [ ] Logic to Pro Tools: Cmd+Shift+G opens Move to New Folder. Ctrl+Cmd+G opens New Group (the mix group).
- [ ] Pro Tools to Live: Cmd+G does nothing, and **Activity** has a note. It must not group tracks.
- [ ] With Live's keys and Pro Tools in front, Cmd+Q quits Pro Tools.
- [ ] Use your own usual keys in a second DAW for an hour. Write down each key that does something you did not expect.

Reaper commands with no default key:

- [ ] In Reaper, give "Item: Heal splits in items" a key. With Pro Tools keys, Cmd+H does it. The editor shows "(your own key in Reaper)".
- [ ] Export a Reaper keymap (`mapper-cli export reaper`) and import it. With Live's keys, Cmd+J joins the selected items without a time selection. Quit the menu bar app for this test.

Keys and presets:

- [ ] On a US layout, with Live's keys and another DAW in front, Cmd and + zooms in.
- [ ] Hold a remapped key for which the app adds Shift on your layout, bring Pro Tools to the front, then release the key. Nothing stays held.
- [ ] With Logic's keys and Live in front, press M. Nothing happens, and **Activity** has a note. (Before, the app sent `0`, which can turn off a clip.) The editor shows "only in" for this key.
- [ ] Rename a saved preset from "studio" to "Studio". It is still in the list with its keys.
- [ ] Load a DAW's keys, so that no saved preset is active. Change **Settings** > "Let the DAW in front handle the key", then switch to a saved preset. The editor asks first.
- [ ] Install this version over 0.1.1-beta. Your keys and saved presets are still there.

## Install

- [ ] Download the `.zip`, open it, move **DAW Shortcuts Mapper** to Applications.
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
- [ ] Pressing a key that another action uses shows which action, and **Use it here and remove it from previous mapping** works.
- [ ] **Reset** brings back the DAW's key. **Remove** leaves the action with no key.
- [ ] The tabs have icons, and the window follows macOS light and dark mode (switch it in System Settings > Appearance while the window is open).
- [ ] Action ids such as `transport.play_stop` are hidden. **Settings > Advanced mode** shows them again, and the choice stays after restarting the app.
- [ ] **Load Preset** drop-down: pick Reaper. The keys you press are now Reaper's own. Change one key: the label becomes "My preset (based on Reaper)".
- [ ] With changes made, pick a DAW in **Load Preset**: the page asks first, then reloads that DAW's original keys. `usermap.backup.json` in the config folder holds your old keys.
- [ ] "Hide actions this DAW doesn't have" removes the rows that say "not available" (also when searching).
- [ ] The drop-down "Show Reaper / Live / Logic Pro / Pro Tools / Cubase / Fender Studio Pro / FL Studio / Bitwig Studio / Reason" changes the text under each action (the key that DAW receives, or "not available").
- [ ] Pressing Cmd+W, Cmd+Q or Cmd+C while recording a key: write down what happened (the window may not receive these).
- [ ] Copy text, then paste it with Cmd+V in the search box. Cmd+A, Cmd+C and Cmd+X work there too. The menu bar shows an **Edit** menu while the window is in front.

## Saved presets

- [ ] Change a key. In **Load Preset** choose "Save current keys as…", type a name and save. The list shows the name under "My presets" and the menu bar item **Preset** shows it with a check mark.
- [ ] Change another key. Choose **Load Preset** > Reaper, then choose your preset again. Both changes are back.
- [ ] With a saved preset active, **Rename** changes its name in the list and in the menu. **Delete** removes it, and your keys stay as they are.
- [ ] In the **Preset** menu, choose another preset. The keys change at once in the DAW, and an open editor window shows them.
- [ ] Make a change with no preset active, then pick a saved preset: the editor asks first, and `usermap.backup.json` holds your old keys.
- [ ] Copy a preset file from `keymaps` to another Mac (or another name). On that Mac, put it in `keymaps`. Within a few seconds it shows in the list, and choosing it works.
- [ ] Put a file with a conflict in `keymaps` (two actions with the same key). It cannot be used: the editor says which two actions, and your keys do not change.
- [ ] Put a file that is not JSON in `keymaps`. The list shows it with a problem and the other presets still work.

## Menu and notices

- [ ] Press a key whose action the DAW in front does not have: the key does nothing. A note is in the editor under **Activity**, with the date and time. **Clear all** empties the list and the log file.
- [ ] Tab, Enter, Esc and the arrow keys still work in the DAW in front.
- [ ] **Settings** > "Let the DAW in front handle the key" makes those keys reach the DAW.
- [ ] **Copy diagnostic info** puts text on the clipboard. It has the version, macOS version and permissions, and no list of your keys.
- [ ] **Send feedback** and **Check for updates** open the right GitHub pages.
- [ ] About five seconds after launch the app looks for a newer release. With the newest version installed, nothing changes in the menu. (To see the update icon, install an older build.) Turn off **Look for updates at launch**, restart: no check is made.
- [ ] Choose **Launch at login**: it gets a check mark. Log out and in: the app starts by itself. Choose it again: the check mark goes, and the app does not start at the next login. (The app writes `~/Library/LaunchAgents/io.github.federico-pepe.daw-shortcut-mapper.plist`.)
- [ ] **Paused** stops the remapping, and **Enabled** turns it back on.
- [ ] In Terminal, run `mapper-cli pause`. Within a second the **Paused** item gets a check mark and the remapping stops. `mapper-cli resume` undoes it. Both lines appear under **Activity**. (You need the command line tool: `cargo run -p mapper-cli -- pause` works from a checkout.)

## Stuck keys

The app sends keys to your DAW. If a key stays down, the DAW acts as if you hold it. Try each case and write down what you saw. For each one, the pass is that nothing keeps repeating or stays held after the step.

- [ ] Hold a remapped key that the DAW repeats (for example a nudge or a zoom key). While you hold it, quit the app from the menu bar. Release the key. The DAW stops at once.
- [ ] Hold a remapped key. While you hold it, press Cmd+Tab to another app. Release the key. Nothing keeps going in either app.
- [ ] Hold a remapped key. While you hold it, choose **Paused** in the menu. Release the key. Nothing keeps going.
- [ ] Use the app for a long time without a pause (a full session). Write down if keys become slow, if the app uses more and more memory (Activity Monitor), or if the app turns itself off. If the tool says the key listener stopped, copy the line from **Activity**.
- [ ] Put the Mac to sleep with the app running, then wake it. Keys still work, and no key is stuck.

## Your own Reaper keys

- [ ] In Reaper, bind a key to a function that has no default key (for example "Options: Toggle metronome"). Within a few seconds the editor shows that function with "(your own key in Reaper)" when you choose Show Reaper.
- [ ] With Live's keys, pressing Live's key for that function in Reaper now does it. Before, the key did nothing.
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

## Wider testing (Phase 1 of the roadmap)

The roadmap asks for facts from more setups before the next phases. Each tester fills one row of this table in the issue (or in a message to the owner) after using the app for a week. A phase 1 pass means two or more testers on each of the main layouts used it for a week without a key problem.

| Question | Write down |
| --- | --- |
| Keyboard layout | US, UK, German, French, Italian, other. For Italian, expect `[`, `]` and backquote to say "unavailable". In every DAW except Live, Reaper and Logic, keys that the layout types with Shift (such as `Cmd+=`, the Mix window) say "unavailable" with the Italian layout, and work with the US layout. |
| DAW and version | Live 12 or Live 11, Reaper 7 or Reaper 6, Logic Pro (version), Pro Tools or Pro Tools First (version), Cubase (edition and version), Fender Studio Pro, FL Studio, Bitwig Studio or Reason (version). |
| Mac | Apple Silicon or Intel, and the macOS version. |
| Your main DAW and your start | Which DAW has your keys, and which DAW you work in most. |
| Days used | How many days, and about how many hours a day. |
| Key problems | Any key that did the wrong thing, did nothing, or stayed down. Include the **Copy diagnostic info** text. |

For Logic Pro, Logic's keys come from Apple's guide and are not checked in the real app. If you have Logic, also do these lines:

- [ ] Open Logic and press a few of your remapped keys. They do what the label says.
- [ ] Run **Copy diagnostic info** while Logic is in front. It must show the front DAW as `logic-pro`. If it does not, the bundle id `com.apple.logic10` is wrong: write down the id you see (`osascript -e 'id of app "Logic Pro"'` in Terminal).

For Pro Tools, the menu keys are checked in Pro Tools First. The other keys come from Avid's guide. If you have Pro Tools or Pro Tools First, also do these lines:

- [ ] Open Pro Tools and press a few of your remapped keys (play, record, split, undo). They do what the label says.
- [ ] Run **Copy diagnostic info** while Pro Tools is in front. It must show the front DAW as `pro-tools`. If it does not, write down the id you see (`osascript -e 'id of app "Pro Tools"'` in Terminal).
- [ ] Try Command+Option+L and Command+P. The guide gives each of them to two functions, so the preset leaves them out. Write down what each key does in your version.

## What to put in an issue

Open **Send feedback** in the menu, then paste what **Copy diagnostic info** gave you, what you did, what you expected and what happened.
