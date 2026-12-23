# Proposed action matches

Reviewed and accepted in full (G, A, B and C) on 2026-12-23, and applied to the data. The proposals come from reading the names of all 1,234 actions that have a key in one DAW only. No proposal was tried in a DAW.

This page is a record of the review. The names that disappeared are in `data/renamed_actions.json`. A key marked "only" works in one window, so the app does not use it today.

## What the matches add

Actions with a usable key in both DAWs:

| | Before | With A | With A and all of B |
| --- | --- | --- | --- |
| Live and Reaper | 35 | 36 | 42 |
| Live and Logic | 42 | 45 | 59 |
| Live and Pro Tools | 31 | 32 | 40 |
| Reaper and Logic | 46 | 48 | 67 |
| Reaper and Pro Tools | 31 | 32 | 38 |
| Logic and Pro Tools | 47 | 54 | 66 |

## G. Two groups that were wrong

The action `track.group` joined two different functions. In Live, Group Tracks (`cmd+g`) puts tracks inside a new group track. In Pro Tools, New Group (`cmd+g`) links faders and edits, and no new track appears.

- **G1.** Move Pro Tools New Group to `group.create`, together with Logic's Create Group for Selected Channel Strips/Tracks (`ctrl+cmd+g`).
- **G2.** Join Live's Group Tracks with Logic's Create Summing Stack (`shift+cmd+g`) and Pro Tools' Move to New Folder (`cmd+alt+shift+n`). In Pro Tools you choose the folder type in a window, so nobody tested this one yet.

## A. Clear matches

| No. | Live | Reaper | Logic | Pro Tools | Why, or what to check |
| --- | --- | --- | --- | --- | --- |
| A1 | Export Audio/Video<br>`cmd+shift+r` | File: Render project to disk...<br>`cmd+alt+r` | Bounce<br>`cmd+b` | Bounce Mix<br>`cmd+alt+b` | Both render the whole song to a file. |
| A2 | Toggle Automation Mode<br>`a` |  | Hide/Show Track Automation (A)<br>`a` |  | Both show or hide automation on the tracks. |
| A3 | Scroll Display to Follow Playback (Option Shift F)<br>`alt+shift+f` |  | Catch Playhead Position<br>`backquote` |  | The view follows the playhead. |
| A4 | Toggle Session/Arrangement View<br>`tab` |  | Switch between Live Loops Grid and Tracks View<br>`l` |  | Clip grid or timeline. |
| A5 | Move Loop by Loop Length<br>`up` (loop_brace only) |  | Move Locators Forward by Cycle Length / Loop Forward by Loop Length<br>`shift+cmd+period` |  | Moves the loop forward by its own length. |
| A6 | Move Loop by Loop Length<br>`down` (loop_brace only) |  | Move Locators Backwards by Cycle Length / Loop Backwards by Loop Le...<br>`shift+cmd+comma` |  | Moves the loop back by its own length. |
| A7 | Insert Silence<br>`cmd+i` (arrangement only) |  | Insert Silence Between Locators (Global)<br>`ctrl+cmd+i` | Insert Silence (Command+Shift+E)<br>`cmd+shift+e` | Inserts empty time and moves the rest later. |
| A8 |  |  | Set Region/Event/Marquee Start to Playhead Position<br>`cmd+bracketleft` | Trim Clip Start to Insertion<br>`alt+shift+7` | Clip start goes to the cursor. |
| A9 |  |  | Set Region/Event/Marquee End to Playhead Position<br>`cmd+bracketright` | Trim Clip End to Insertion<br>`alt+shift+8` | Clip end goes to the cursor. |
| A10 |  |  | Flashback Capture as Recording<br>`shift+r` | Retrospective Record<br>`alt+shift+z` | Keeps what you played without recording. |
| A11 |  |  | Enable/Disable Groups<br>`shift+g` | Suspend All Groups<br>`cmd+shift+g` | Turns all mix and edit groups off and on. |
| A12 |  |  | Open Movie<br>`alt+cmd+o` | Import Video<br>`cmd+alt+shift+i` | Both bring a video into the project. |
| A13 | Insert Warp Marker<br>`cmd+i` | Item: Add stretch marker at cursor<br>`shift+w` |  |  | A warp marker is a stretch marker. |
| A14 |  | Toggle show master tempo envelope<br>`alt+t` | Show/Hide Tempo Track<br>`shift+cmd+t` |  | Shows the tempo curve. |
| A15 |  | View: Jump (go) to time window<br>`cmd+j` | Go to Position<br>`slash` |  | Asks for a position and goes there. |
| A16 |  | Item navigation: Move cursor left to edge of item<br>`cmd+bracketleft` |  | Locate cursor to previous Clip boundary/sync point<br>`alt+tab` (edit_window_tab_to_transients_off only) | Cursor goes to the previous clip edge. |
| A17 |  | Item navigation: Move cursor right to edge of item<br>`cmd+bracketright` |  | Locate cursor to next Clip-boundary/sync point<br>`tab` (edit_window_tab_to_transients_off only) | Cursor goes to the next clip edge. |
| A18 | Insert Return Track<br>`cmd+alt+t` |  | Create New Auxiliary Channel Strip<br>`ctrl+n` (mixer only) |  | A return track is an aux channel. |
| A19 |  |  | Select Unused<br>`shift+u` (project_audio only) | Select Unused Clips<br>`cmd+shift+u` (clip_list only) | Selects unused audio in the file or clip list. |

## B. Please check

| No. | Live | Reaper | Logic | Pro Tools | Why, or what to check |
| --- | --- | --- | --- | --- | --- |
| B1 | Consolidate Selection into Clip<br>`cmd+j` | Item: Glue items within time selection<br>`cmd+shift+g` | Join Regions/Notes<br>`cmd+j` | Consolidate Clip<br>`alt+shift+3` | Reaper's key glues only what is inside a time selection. Your data links Consolidate to command 41588, which also works without one but has no key. |
| B2 | Crop Selected Clips<br>`cmd+shift+j` |  | Crop Regions/Cells outside Locators/Playable Range or Marquee Selec...<br>`cmd+backslash` | Trim Clip to Selection<br>`cmd+t` | Keep only the selected part. Logic uses the locators or the marquee. |
| B3 | Optimize Arrangement Width (W)<br>`w` | View: Zoom out project<br>`cmd+pagedown` |  | Zoom to show entire session horizontally without affecting vertical...<br>`cmd+ctrl+bracketleft` | Live fits the content of the focused view, so in a clip it fits the clip. |
| B4 | Zoom to Arrangement Time Selection (Z)<br>`z` | View: Zoom time selection<br>`cmd+pageup` |  | Horizontal zoom to selection, including MIDI events<br>`ctrl+alt+f` | Is Live's `z` your "zoom to selection"? |
| B5 | Optimize Arrangement Height (H)<br>`h` |  |  | Fit all shown tracks in the Edit window<br>`cmd+ctrl+alt+up` | Fit all tracks in the window height. |
| B6 | Hide/Show Overview<br>`cmd+alt+o` | View: Show navigator window<br>`cmd+alt+v` |  | Show/Hide Universe display<br>`alt+7` | A small map of the whole song. |
| B7 | Hide/Show Clip View<br>`cmd+alt+3` |  | Show/Hide Piano Roll<br>`p` | Open Docked MIDI Editor (Shift+Option+Control+Equal (=))<br>`ctrl+alt+shift+equal` | The note editor at the bottom of the window. Live's Clip View also shows audio. |
| B8 |  |  | Open Piano Roll<br>`cmd+4` | Open/Close MIDI Editor<br>`ctrl+equal` | The note editor in its own window. Logic only opens it. |
| B9 |  | View: Toggle master track visible<br>`cmd+alt+m` | Show/Hide Output Track<br>`shift+cmd+m` |  | Master track in the track list. |
| B10 |  | View: Show project bay window<br>`cmd+b` | Open Project Audio<br>`cmd+8` |  | List of the media in the project. |
| B11 |  | View: Show FX browser window<br>`shift+f` | Search and Add Plug-in<br>`ctrl+cmd+p` |  | Find and add a plug-in. |
| B12 | Hide/Show Browser (Cmd Option B)<br>`cmd+alt+b` | Media explorer: Show/hide media explorer (50124)<br>`cmd+alt+x` | Show/Hide Browser<br>`b` | Open new Workspace (default)<br>`alt+i` | Pro Tools opens a separate window. |
| B13 | Nudge Selection Left/Right<br>`left` (arrangement only) | Time selection: Nudge left<br>`comma` | Nudge Region/Event/Marquee Position Left by Nudge Value<br>`alt+left` |  | Move the selection left. The distance follows each DAW's own setting. |
| B14 | Nudge Selection Left/Right<br>`right` (arrangement only) | Time selection: Nudge right<br>`period` | Nudge Region/Event/Marquee Position Right by Nudge Value<br>`alt+right` |  | The same, to the right. |
| B15 |  | Item properties: Pitch item up one semitone<br>`shift+0` | Transpose KeySignature/Chord/Region/Event +1 Semitone, Nudge Automa...<br>`alt+up` | Transpose up one semitone<br>`up` (midi_notes_view only) | Reaper changes the pitch of audio items. |
| B16 |  | Item properties: Pitch item down one semitone<br>`shift+9` | Transpose KeySignature/Chord/Region/Event -1 Semitone, Nudge Automa...<br>`alt+down` | Transpose down one semitone<br>`down` (midi_notes_view only) | The same, down. |
| B17 | Create Fade/Crossfade<br>`cmd+alt+f` | Item: Crossfade items within time selection<br>`x` |  | Create Fades (open Fades dialog)<br>`cmd+f` | Reaper makes the crossfade only, not single fades. |
| B18 |  | Item properties: Normalize items (each item separately) to +0dB peak<br>`cmd+shift+n` | Normalize Region/Cell Gain<br>`ctrl+alt+g` |  | Logic normalizes the region gain. |
| B19 |  | Item: Remove content (trim) behind items<br>`shift+x` | Remove Overlaps<br>`backslash` (main_window_tracks only) |  | Removes the hidden part of overlapping clips. |
| B20 |  |  | Shuffle Left<br>`alt+bracketleft` | Snap to Previous (Option+Control+, (comma))<br>`ctrl+alt+comma` | Clip moves left until it touches the previous one. |
| B21 |  |  | Shuffle Right<br>`alt+bracketright` | Snap to Next (Option+Control+. (period))<br>`ctrl+alt+period` | Clip moves right until it touches the next one. |
| B22 |  |  | Bounce Tracks in Place<br>`ctrl+cmd+b` | Commit Track<br>`alt+shift+c` | Turns the track into audio. |
| B23 |  |  | Toggle Autopunch Mode<br>`ctrl+alt+cmd+p` | QuickPunch (Command+Shift+P)<br>`cmd+shift+p` | Punch recording, but Pro Tools punches by hand during playback. |
| B24 |  |  | Play from Selection<br>`shift+space` | Selection > Play Edit Selection (Option+[)<br>`alt+bracketleft` | Logic starts at the selection. Pro Tools also stops at its end. |
| B25 |  | Transport: Fast forward a little bit<br>`cmd+right` | Forward<br>`period` |  | A small jump forward. The distance differs. |
| B26 |  | Transport: Rewind a little bit<br>`cmd+left` | Rewind<br>`comma` |  | A small jump back. The distance differs. |
| B27 | Record to Session View (Cmd Shift F9)<br>`cmd+shift+f9` |  | Enable Performance Recording On/Off<br>`ctrl+p` |  | Records the clip grid. Live records into Session, Logic into the timeline. |
| B28 | Toggle MIDI Map Mode<br>`cmd+m` |  | Learn new Controller Assignment<br>`cmd+l` |  | Assign a MIDI controller to a parameter. |
| B29 | Toggle Draw Mode (Pitch Lock Off)<br>`b` |  |  | Pencil tool<br>`f10` | Live goes back with the same key. Pro Tools does not. |
| B30 |  |  | Delete Redundant Automation Points<br>`ctrl+backspace` | Thin Automation<br>`cmd+alt+t` | Fewer automation points. Pro Tools may change the curve a little. |
| B31 | Invert Note Selection<br>`cmd+shift+a` |  | Invert Selection<br>`shift+i` |  | Live inverts notes only. |
| B32 | Select Loop Brace Contents (Cmd Shift L)<br>`cmd+shift+l` |  | Select All Inside Locators<br>`shift+l` |  | Select everything inside the loop. |
| B33 |  |  | Toggle Next Region/Cell/Event or Move Marquee Start (or Extend Marq...<br>`shift+right` | Extend selection to include next Clip<br>`ctrl+shift+tab` | Logic toggles the next clip. |
| B34 |  |  | Toggle Previous Region/Cell/Event or Move Marquee Start (or Extend ...<br>`shift+left` | Extend selection to include previous Clip<br>`ctrl+alt+shift+tab` | Logic toggles the previous clip. |
| B35 |  | Take: Crop to active take in items<br>`alt+shift+t` | Flatten Take Folder/Cell<br>`alt+shift+u` |  | Keep the chosen take and remove the rest. Logic also ends the take folder. |
| B36 |  | Take: Delete active take from items (prompt to confirm)<br>`cmd+shift+t` | Delete Take or Comp<br>`alt+shift+backspace` |  | Delete the current take. |
| B37 | Show Take Lanes<br>`cmd+alt+u` | Options: Show all takes (when room)<br>`cmd+l` | Un/disclose Take Folder<br>`alt+f` |  | Show all takes. |
| B38 | Show Grouped Tracks<br>`plus` |  | Open Track Stack<br>`ctrl+cmd+right` |  | Unfold a group track. |
| B39 | Hide Grouped Tracks<br>`minus` |  | Close Track Stack<br>`ctrl+cmd+left` |  | Fold a group track. |
| B40 | Ungroup Tracks<br>`cmd+shift+g` (tracks only) |  | Flatten Stack<br>`shift+cmd+u` |  | Remove the group track, keep the tracks inside. |
| B41 |  | Tempo envelope: Insert tempo/time signature change marker at edit c...<br>`shift+c` | Create Time Signature Change<br>`ctrl+alt+shift+t` |  | Reaper's window sets tempo and time signature. |
| B42 |  | Create measure from time selection (detect tempo, detect number of ...<br>`alt+shift+c` |  | Identify Beat<br>`cmd+i` | Set the tempo from selected audio. |
| B43 | Delete Time<br>`cmd+shift+backspace` (arrangement only) |  | Cut Section Between Locators (Global)<br>`ctrl+cmd+x` |  | Remove time. Logic also copies it. |
| B44 |  | Close current project tab<br>`cmd+f4` | Close Project<br>`alt+cmd+w` | Close session<br>`cmd+shift+w` | A Reaper project is a tab. |
| B45 | Zoom Back from Arrangement Time Selection (X)<br>`x` |  | Navigation: Back<br>`alt+z` |  | Back to the zoom you had before. |
| B46 | Scroll Editor Vertically<br>`pageup` |  | Page Up<br>`pageup` |  | Page up. Live scrolls the editor in focus. |
| B47 | Scroll Editor Vertically<br>`pagedown` |  | Page Down<br>`pagedown` |  | Page down. |
| B48 | Scroll Editor Horizontally<br>`cmd+pageup` |  | Page Left<br>`home` |  | Page left. |
| B49 | Scroll Editor Horizontally<br>`cmd+pagedown` |  | Page Right<br>`end` |  | Page right. |
| B50 | Move Up/Down Between Scenes (One at a Time)<br>`down` (session_scenes only) |  | Select Next Scene<br>`alt+right` (live_loops_grid only) |  | Next scene in the clip grid. |
| B51 | Move Up/Down Between Scenes (One at a Time)<br>`up` (session_scenes only) |  | Select Previous Scene<br>`alt+left` (live_loops_grid only) |  | Previous scene in the clip grid. |
| B52 | Delete Warp Marker<br>`backspace` (sample_editor only) |  |  | Delete all Warp markers in a selection<br>`backspace` (elastic_audio only) | Live deletes one marker, Pro Tools all in the selection. |
| B53 |  |  | Export Region Information<br>`ctrl+e` (project_audio only) | Export Clip Definition<br>`cmd+shift+y` (clip_list only) | Write clip information into the audio files. |
| B54 |  | Screenset: Load window set #01<br>`f7` | Recall Screenset 1<br>`1` |  | Saved window layout 1. |
| B55 |  | Screenset: Load window set #02<br>`f8` | Recall Screenset 2<br>`2` |  | Saved window layout 2. |
| B56 |  | Screenset: Load window set #03<br>`f9` | Recall Screenset 3<br>`3` |  | Saved window layout 3. |

## C. Reaper commands with no default key

These connect an action to a Reaper command. They do not add a key by themselves. They work when you export a Reaper keymap, or when you gave the command a key in Reaper.

| No. | Action | Has a key in | Reaper command | Note |
| --- | --- | --- | --- | --- |
| C1 | Reverse Audio Clip Selection | Live, Logic | 40270: Item: Reverse items to new take | Makes a new take. |
| C2 | Heal Separation | Pro Tools | 40548: Item: Heal splits in items |  |
| C3 | Lock/Unlock Clips | Pro Tools | 40687: Item properties: Toggle lock |  |
| C4 | Move Region/Event to Playhead Position (Pickup Clock) | Logic | 41205: Item edit: Move position of item to edit cursor |  |
| C5 | Set Region/Event/Marquee Start to Playhead Position | Logic | 41305: Item edit: Trim left edge of item to edit cursor |  |
| C6 | Set Region/Event/Marquee End to Playhead Position | Logic | 41311: Item edit: Trim right edge of item to edit cursor |  |
| C7 | Delete Fades/Crossfades in Selected Clip(s) | Live | 41193: Item: Remove fade in and fade out |  |
| C8 | Fade to Start | Pro Tools | 40509: Item: Fade items in to cursor |  |
| C9 | Fade to End | Pro Tools | 40510: Item: Fade items out from cursor |  |
| C10 | Loop Regions/Cells/Folder On/Off | Logic, Pro Tools | 40636: Item properties: Loop item source | Loops the audio source. |
| C11 | Trim Clip to File Boundaries | Pro Tools | 42228: Item: Set item start/end to source media start/end |  |
| C12 | Nudge the selected clip gain up | Pro Tools | 41925: Item: Nudge items volume +1dB |  |
| C13 | Nudge the selected clip gain down | Pro Tools | 41924: Item: Nudge items volume -1dB |  |
| C14 | Remove Silence from Audio Region | Logic, Pro Tools | 40315: Item: Auto trim/split items (remove silence)... |  |
| C15 | Deselect All | Logic | 40769: Unselect (clear selection of) all tracks/items/envelope points |  |
| C16 | Invert Selection | Logic | 41115: Item: Invert selection |  |
| C17 | Select Next Region/Cell/Event or Move Marquee End (or Marquee Point) to Next Transient | Logic | 40417: Item navigation: Select and move to next item |  |
| C18 | Select Previous Region/Cell/Event or Move Marquee End (or Marquee Point) to Previous Transient | Logic | 40416: Item navigation: Select and move to previous item |  |
| C19 | Transpose Region/Event +12 Semitone, Nudge Automation Up 10 Steps or Move Marquee Bottom Up 1 Track | Logic, Pro Tools | 40515: Item properties: Pitch item up one octave | Audio items only. |
| C20 | Transpose Region/Event -12 Semitone, Nudge Automation Down 10 Steps or Move Marquee Bottom Down 1 Track | Logic, Pro Tools | 40516: Item properties: Pitch item down one octave | Audio items only. |
| C21 | Link Timeline and Edit selection | Pro Tools | 40621: Options: Toggle loop points linked to time selection |  |
| C22 | Go to Selection Start | Logic, Pro Tools | 40630: Go to start of time selection |  |
| C23 | Go to Selection End | Logic, Pro Tools | 40631: Go to end of time selection |  |
| C24 | Go to Left Locator | Logic | 40632: Go to start of loop |  |
| C25 | Go to Right Locator | Logic | 40633: Go to end of loop |  |
| C26 | Delete Marker | Logic | 40613: Markers: Delete marker near cursor |  |
| C27 | Rename Marker | Logic | 40614: Markers: Edit marker near cursor | Opens the marker window. |
| C28 | Mute Off for All | Logic | 40339: Track: Unmute all tracks |  |
| C29 | Clear/Recall Solo | Logic | 40340: Track: Unsolo all tracks | Reaper only clears, it does not bring the solos back. |
| C30 | Create Summing Stack | Logic | 42785: Track: Move tracks to new folder | If you accept G2, this command goes to Live's Group Tracks as well. |
| C31 | Set All Tracks to Automation Read | Logic | 40086: Automation: Set all tracks automation mode to read |  |
| C32 | Set All Tracks to Automation Touch | Logic | 40087: Automation: Set all tracks automation mode to touch |  |
| C33 | Set All Tracks to Automation Latch | Logic | 40266: Automation: Set all tracks automation mode to latch |  |
| C34 | Insert MIDI clip | Live | 40214: Insert new MIDI item... | A normal MIDI item. |
| C35 | Tap Tempo - Smart Tempo Editor | Logic | 1134: Transport: Tap tempo |  |
| C36 | Toggle Autopunch Mode | Logic | 40076: Record: Set record mode to time selection auto-punch | Turns it on. It does not turn it off. |
| C37 | Enable or disable pre/post-roll time | Pro Tools | 41819: Pre-roll: Toggle pre-roll on record | Pre-roll on record only. |
| C38 | Flashback Capture as Recording | Logic | 40211: MIDI: Insert recent retroactively recorded MIDI for armed and selected tracks | MIDI only. |
| C39 | Delete Warp Marker | Live | 41859: Item: Remove stretch marker at current position | At the cursor. |
| C40 | Bounce Regions/Cells in Place | Logic | 41999: Item: Render items to new take | Makes a new take. |
