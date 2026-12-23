# Cubase preset (design)

Step B of `docs/superpowers/plans/2026-12-22-more-daw-presets.md`. It makes `data/presets/cubase/macos.json`.

## Source

- Steinberg, Cubase Pro 16 Operation Manual (16.0.0, 2026-11-04), chapter "Key Commands", section "Default Key Commands", pages 1510 to 1523. The owner downloaded the PDF from steinberg.help on 2026-12-23.
- The section has 25 categories. The table has 257 rows (a range such as "Set Marker 3 to 9" is one row per number). 211 have a key on the main keyboard and 44 have only numeric keypad keys. Two are left out: one uses the Insert key, which Mac keyboards do not have, and the key text of the other is not clear.
- `Ctrl/Cmd` is Command on a Mac and `Alt/Opt` is Option. `Return` is the main key and `Enter` is the keypad key.
- Cubase is not installed on the Mac where this was built. No key is checked in the app.
- The app id `com.steinberg.cubase16` follows the pattern of versions 11 and 13, which appear in reports from real installs. It is not checked.

## Decisions

- The first version left the keypad keys out. They were added later the same day, together with keypad support in the app: Record, Cycle, Go to Project Start, the locators, cycle markers, workspaces and MediaBay. The tables below show the first version.
- `shift_fallback` is `false`, as for Pro Tools. In Cubase, Shift and a number go to a marker, so an added Shift could start another function.
- Two keys for one function: the first one is used, except for Delete, where Backspace is used because it is the main delete key of a Mac.
- No Cubase key is limited to one window. The manual does not say where a key works.

## Doubts

These functions have their own action or a match that a person with Cubase should look at.

| Cubase function | Action | Doubt |
| --- | --- | --- |
| Automation: Read Automation for All Tracks On/Off | `automation.toggle_read_all` | Logic's automation.all_read sets all tracks to Read; this one turns Read on and off |
| Edit: Enter Time Signature | `tempo.enter_time_signature` | Reaper and Logic (tempo.insert_change_marker) insert a change at the cursor; this one opens the entry field |
| Edit: Group Editing on Selected Tracks On/Off | `track.toggle_group_editing` | similar to group.toggle_enabled, but it works on folder tracks |
| Edit: Invert | `edit.invert` | the manual lists it next to Invert Selection and does not say what it inverts |
| Edit: Lock | `clip.lock` | Pro Tools has one key that locks and unlocks (clip.toggle_lock) |
| Edit: Unlock | `clip.unlock` | see clip.lock |
| Navigate: Toggle Selection | `edit.toggle_selection` | macOS uses Cmd+Space for Spotlight by default |
| Project: Colors | `window.open_project_colors` | may be the same as window.toggle_colors (Logic) |
| Project: Open Tempo Track Editor | `window.open_tempo_editor` | Reaper and Logic show the tempo in the project window (view.toggle_tempo_envelope) |
| Project: Set Track/Event Color | `clip.set_color` | may be the same as window.toggle_colors (Logic) |
| Transport: Locators to Selection | `loop.set_from_selection` | Logic's loop.set_from_selection_and_enable also turns the cycle on |

These matches join functions that are close but not checked: Open MediaBay with the browser of the other DAWs, Object Selection Tool with the Grabber, Range Selection Tool with the Selector, Draw Tool with the draw mode of Live, Zoom In Tracks with the track height, Track Versions with Logic's track alternatives, and Return (Open/Close Editor) with Logic's Show/Hide Editor.

## Functions that share an action with another DAW

119 functions. They were matched by name and description, not tried in the DAWs.

| Cubase function | Key | Action | Other DAWs |
| --- | --- | --- | --- |
| Add Track: Add Track | `t` | `track.new` | Logic `alt+cmd+n`, Pro Tools `cmd+shift+n` |
| Audio: Crossfade | `x` | `clip.create_fade` | Live `cmd+alt+f`, Reaper `x`, Pro Tools `cmd+f` |
| Devices (Studio): MixConsole | `f3` | `view.toggle_mixer` | Live `cmd+alt+m`, Reaper `cmd+m`, Logic `x`, Pro Tools `cmd+equal` |
| Devices (Studio): On-Screen Keyboard | `alt+k` | `window.show_virtual_keyboard` | Reaper `alt+b`, Pro Tools `shift+k` |
| Devices (Studio): Video Player | `f8` | `window.toggle_video` | Live `cmd+alt+v`, Reaper `cmd+shift+v` |
| Editors: Edit In-Place | `cmd+shift+i` | `clip.open_inline_editors` | Reaper `e` |
| Editors: Open Score Editor | `cmd+r` | `window.open_score_editor` | Logic `cmd+5` |
| Editors: Open/Close Editor | `enter` | `window.toggle_editor` | Logic `e` |
| Edit: Auto-Scroll On/Off | `f` | `view.toggle_follow` | Live `alt+shift+f`, Logic `backquote` |
| Edit: Copy | `cmd+c` | `edit.copy` | Live `cmd+c`, Reaper `cmd+c`, Logic `cmd+c`, Pro Tools `cmd+c` |
| Edit: Cut | `cmd+x` | `edit.cut` | Live `cmd+x`, Reaper `cmd+x`, Logic `cmd+x`, Pro Tools `cmd+x` |
| Edit: Cut Time | `cmd+shift+x` | `edit.cut_in_time_selection` | Live `cmd+shift+x`, Reaper `cmd+shift+x` |
| Edit: Delete | `backspace` | `clip.delete` | Live `backspace`, Reaper `backspace`, Pro Tools `backspace` |
| Edit: Delete Time | `shift+backspace` | `time.delete` | Live `cmd+shift+backspace` (one window only), Logic `ctrl+cmd+x` |
| Edit: Duplicate | `cmd+d` | `clip.duplicate` | Live `cmd+d`, Reaper `cmd+d`, Pro Tools `cmd+d` |
| Edit: Find Track/Channel | `cmd+f` | `track.search_and_select` | Logic `ctrl+cmd+t` |
| Edit: Group | `cmd+g` | `clip.group` | Reaper `g`, Pro Tools `cmd+alt+g` |
| Edit: Insert Silence | `cmd+shift+e` | `time.insert_silence` | Live `cmd+i` (one window only), Logic `ctrl+cmd+i`, Pro Tools `cmd+shift+e` |
| Edit: Invert Selection | `cmd+alt+i` | `edit.invert_selection` | Live `cmd+shift+a`, Logic `shift+i` |
| Edit: Move Event Start/Range Start to Cursor | `cmd+l` | `clip.move_to_playhead` | Logic `semicolon` |
| Edit: Move Events to Front | `u` | `clip.bring_to_front` | Pro Tools `alt+shift+f` |
| Edit: Mute | `m` | `track.mute` | Live `0` (one window only), Logic `m`, Pro Tools `shift+m` |
| Edit: Mute/Unmute Objects | `alt+m` | `clip.toggle_mute` | Live `0`, Reaper `alt+m`, Logic `ctrl+m`, Pro Tools `cmd+m` |
| Edit: Paste | `cmd+v` | `edit.paste` | Live `cmd+v`, Reaper `cmd+v`, Logic `cmd+v`, Pro Tools `cmd+v` |
| Edit: Paste Time | `cmd+shift+v` | `clip.insert_time_and_paste` | Live `cmd+shift+v`, Reaper `shift+v` |
| Edit: Record Enable | `r` | `track.arm` | Live `c`, Logic `ctrl+r`, Pro Tools `shift+r` |
| Edit: Redo | `cmd+shift+z` | `edit.redo` | Live `cmd+shift+z`, Reaper `cmd+shift+z`, Logic `shift+cmd+z`, Pro Tools `cmd+shift+z` |
| Edit: Rename First Selected Track | `alt+f2` | `edit.rename` | Live `cmd+r`, Logic `shift+enter` |
| Edit: Rename Selected Events | `f2` | `clip.rename` | Logic `shift+n`, Pro Tools `cmd+alt+shift+r` |
| Edit: Repeat | `cmd+k` | `clip.repeat` | Logic `cmd+r`, Pro Tools `alt+r` |
| Edit: Select All | `cmd+a` | `edit.select_all` | Live `cmd+a`, Reaper `cmd+a`, Logic `cmd+a`, Pro Tools `cmd+a` |
| Edit: Select None | `cmd+shift+a` | `edit.deselect_all` | Logic `shift+d` |
| Edit: Snap On/Off | `j` | `grid.toggle_snap` | Live `cmd+4`, Reaper `alt+s`, Logic `cmd+g` |
| Edit: Solo | `s` | `track.solo` | Live `s`, Logic `s`, Pro Tools `shift+s` |
| Edit: Split At Cursor | `alt+x` | `clip.split` | Live `cmd+e`, Reaper `s`, Logic `cmd+t`, Pro Tools `cmd+e` |
| Edit: Split Range | `shift+x` | `clip.split_at_time_selection` | Live `cmd+shift+e` (one window only), Reaper `shift+s`, Logic `alt+cmd+t` |
| Edit: Stationary Cursor | `alt+c` | `view.toggle_scroll_in_play` | Logic `ctrl+backquote` |
| Edit: Undo | `cmd+z` | `edit.undo` | Live `cmd+z`, Reaper `cmd+z`, Logic `cmd+z`, Pro Tools `cmd+z` |
| Edit: Ungroup | `cmd+u` | `clip.ungroup` | Reaper `u`, Pro Tools `cmd+alt+u` |
| File: Close | `cmd+w` | `window.close_window` | Logic `cmd+w` |
| File: New | `cmd+n` | `file.new` | Live `cmd+n`, Reaper `cmd+n`, Logic `cmd+n`, Pro Tools `cmd+n` |
| File: Open | `cmd+o` | `file.open` | Live `cmd+o`, Reaper `cmd+o`, Logic `cmd+o`, Pro Tools `cmd+o` |
| File: Quit | `cmd+q` | `file.quit_app` | Live `cmd+q`, Reaper `cmd+q`, Logic `cmd+q`, Pro Tools `cmd+q` |
| File: Save | `cmd+s` | `file.save` | Live `cmd+s`, Reaper `cmd+s`, Logic `cmd+s`, Pro Tools `cmd+s` |
| File: Save As | `cmd+shift+s` | `file.save_as` | Live `cmd+shift+s`, Reaper `cmd+alt+s`, Logic `shift+cmd+s`, Pro Tools `cmd+ctrl+s` |
| File: Save New Version | `cmd+alt+s` | `file.save_new_version` | Reaper `cmd+alt+shift+s` |
| Focus: Next | `tab` | `focus.next_control` | Live `tab` (one window only) |
| Focus: Previous | `shift+tab` | `focus.previous_control` | Live `shift+tab` (one window only) |
| Media: Open MediaBay | `f5` | `view.toggle_browser` | Live `cmd+alt+b`, Reaper `cmd+alt+x`, Logic `b`, Pro Tools `alt+i` |
| Media: Search MediaBay | `shift+f5` | `browser.search` | Live `cmd+f`, Logic `cmd+f` |
| Navigate: Add Down | `shift+down` | `track.extend_to_next` | Reaper `cmd+alt+shift+down`, Logic `shift+down` |
| Navigate: Add Left | `shift+left` | `edit.extend_selection_previous` | Logic `shift+left`, Pro Tools `ctrl+alt+shift+tab` |
| Navigate: Add Right | `shift+right` | `edit.extend_selection_next` | Logic `shift+right`, Pro Tools `ctrl+shift+tab` |
| Navigate: Add Up | `shift+up` | `track.extend_to_previous` | Reaper `cmd+alt+shift+up`, Logic `shift+up` |
| Navigate: Down | `down` | `track.go_to_next` | Reaper `cmd+alt+down`, Logic `down` |
| Navigate: Left | `left` | `edit.select_previous` | Logic `left` |
| Navigate: Page Down | `pagedown` | `editor.scroll_down` | Live `pagedown`, Logic `pagedown` |
| Navigate: Page Up | `pageup` | `editor.scroll_up` | Live `pageup`, Logic `pageup` |
| Navigate: Right | `right` | `edit.select_next` | Logic `right` |
| Navigate: Up | `up` | `track.go_to_previous` | Reaper `cmd+alt+up`, Logic `up` |
| Nudge: Left | `cmd+left` | `selection.nudge_left` | Live `left` (one window only), Reaper `comma`, Logic `alt+left` |
| Nudge: Nudge End Left | `alt+shift+left` | `selection.nudge_length_left` | Logic `alt+shift+left` |
| Nudge: Nudge End Right | `alt+right` | `selection.nudge_length_right` | Logic `alt+shift+right` |
| Nudge: Right | `cmd+right` | `selection.nudge_right` | Live `right` (one window only), Reaper `period`, Logic `alt+right` |
| Project: Open Markers | `cmd+m` | `window.show_marker_manager` | Reaper `cmd+alt+shift+r` |
| Project: Remove Selected Tracks | `shift+delete` | `track.delete` | Live `backspace` (one window only), Logic `cmd+backspace` |
| Project: Setup | `shift+s` | `file.project_settings` | Reaper `alt+enter`, Logic `alt+p` |
| Quantize: Quantize | `q` | `clip.quantize` | Live `cmd+u`, Logic `q`, Pro Tools `cmd+0` |
| Tool: Draw Tool | `8` | `edit.toggle_draw_mode` | Live `b`, Pro Tools `f10` |
| Tool: Next Tool | `f10` | `edit.next_tool` | Logic `alt+pagedown`, Pro Tools `escape` (one window only) |
| Tool: Object Selection Tool | `1` | `edit.tool_grabber` | Pro Tools `f8` |
| Tool: Previous Tool | `f9` | `edit.previous_tool` | Logic `alt+pageup` |
| Tool: Range Selection Tool | `2` | `edit.tool_selector` | Pro Tools `f7` |
| Tool: Zoom Tool | `6` | `edit.tool_zoomer` | Pro Tools `f5` |
| Track Versions: Duplicate Version | `cmd+shift+d` | `track.duplicate_alternative` | Logic `ctrl+alt+cmd+d` |
| Track Versions: New Version | `cmd+shift+n` | `track.new_alternative` | Logic `ctrl+alt+cmd+n` |
| Track Versions: Next Version | `cmd+shift+h` | `track.activate_next_alternative` | Logic `ctrl+alt+up` |
| Track Versions: Previous Version | `cmd+shift+g` | `track.activate_previous_alternative` | Logic `ctrl+alt+down` |
| Transport: Activate Metronome | `c` | `transport.metronome_toggle` | Live `o`, Logic `k` |
| Transport: Enter Project Cursor Position | `shift+p` | `view.jump_to_time` | Reaper `cmd+j`, Logic `slash` |
| Transport: Locate Next Event | `n` | `cursor.move_to_next_clip_boundary` | Reaper `cmd+bracketright`, Pro Tools `tab` (one window only) |
| Transport: Locate Next Hitpoint | `alt+n` | `cursor.move_to_next_transient` | Reaper `tab`, Logic `ctrl+period`, Pro Tools `tab` (one window only) |
| Transport: Locate Next Marker | `shift+n` | `marker.go_to_next` | Reaper `bracketright` |
| Transport: Locate Previous Event | `b` | `cursor.move_to_previous_clip_boundary` | Reaper `cmd+bracketleft`, Pro Tools `alt+tab` (one window only) |
| Transport: Locate Previous Hitpoint | `alt+b` | `cursor.move_to_previous_transient` | Reaper `shift+tab`, Logic `ctrl+comma`, Pro Tools `alt+tab` (one window only) |
| Transport: Locate Previous Marker | `shift+b` | `marker.go_to_previous` | Reaper `bracketleft` |
| Transport: Locate Selection Start | `l` | `cursor.go_to_selection_start` | Logic `ctrl+home`, Pro Tools `down` (one window only) |
| Transport: Play Selection Range | `alt+space` | `transport.play_from_selection` | Logic `shift+space`, Pro Tools `alt+bracketleft` |
| Transport: Set Marker 1 | `cmd+1` | `marker.add_one` | Reaper `cmd+1` |
| Transport: Set Marker 2 | `cmd+2` | `marker.add_two` | Reaper `cmd+2` |
| Transport: Set Marker 3 | `cmd+3` | `marker.add_three` | Reaper `cmd+3` |
| Transport: Set Marker 4 | `cmd+4` | `marker.add_four` | Reaper `cmd+4` |
| Transport: Set Marker 5 | `cmd+5` | `marker.add_five` | Reaper `cmd+5` |
| Transport: Set Marker 6 | `cmd+6` | `marker.add_six` | Reaper `cmd+6` |
| Transport: Set Marker 7 | `cmd+7` | `marker.add_seven` | Reaper `cmd+7` |
| Transport: Set Marker 8 | `cmd+8` | `marker.add_eight` | Reaper `cmd+8` |
| Transport: Set Marker 9 | `cmd+9` | `marker.add_nine` | Reaper `cmd+9` |
| Transport: Start/Stop | `space` | `transport.play_stop` | Live `space`, Reaper `space`, Logic `space`, Pro Tools `space` |
| Transport: To Marker 1 | `shift+1` | `marker.go_to_one` | Reaper `1` |
| Transport: To Marker 2 | `shift+2` | `marker.go_to_two` | Reaper `2` |
| Transport: To Marker 3 | `shift+3` | `marker.go_to_three` | Reaper `3` |
| Transport: To Marker 4 | `shift+4` | `marker.go_to_four` | Reaper `4` |
| Transport: To Marker 5 | `shift+5` | `marker.go_to_five` | Reaper `5` |
| Transport: To Marker 6 | `shift+6` | `marker.go_to_six` | Reaper `6` |
| Transport: To Marker 7 | `shift+7` | `marker.go_to_seven` | Reaper `7` |
| Transport: To Marker 8 | `shift+8` | `marker.go_to_eight` | Reaper `8` |
| Transport: To Marker 9 | `shift+9` | `marker.go_to_nine` | Reaper `9` |
| Window Zones: Show/Hide Overview | `alt+o` | `view.toggle_overview` | Live `cmd+alt+o`, Reaper `cmd+alt+v`, Pro Tools `alt+7` |
| Window Zones: Show/Hide Transport Zone | `cmd+alt+t` | `view.toggle_transport` | Reaper `cmd+alt+t` |
| Zoom: Zoom Full | `shift+f` | `view.zoom_out_project` | Live `w`, Reaper `cmd+pagedown`, Pro Tools `cmd+ctrl+bracketleft` |
| Zoom: Zoom In | `h` | `view.zoom_in` | Live `cmd+plus`, Reaper `up`, Logic `cmd+right`, Pro Tools `cmd+bracketright` |
| Zoom: Zoom In On Waveform Vertically | `alt+h` | `view.peaks_zoom_in` | Reaper `shift+up`, Logic `cmd+equal` |
| Zoom: Zoom In Tracks | `cmd+down` | `view.track_height_increase` | Live `alt+plus`, Logic `alt+cmd+down`, Pro Tools `ctrl+up` |
| Zoom: Zoom In Vertically | `shift+h` | `view.zoom_in_vertical` | Reaper `pageup`, Logic `cmd+down`, Pro Tools `cmd+shift+bracketright` |
| Zoom: Zoom Out | `g` | `view.zoom_out` | Live `cmd+minus`, Reaper `down`, Logic `cmd+left`, Pro Tools `cmd+bracketleft` |
| Zoom: Zoom Out Of Waveform Vertically | `alt+g` | `view.peaks_zoom_out` | Reaper `shift+down`, Logic `cmd+minus` |
| Zoom: Zoom Out Tracks | `cmd+up` | `view.track_height_decrease` | Live `alt+minus`, Logic `alt+cmd+up`, Pro Tools `ctrl+down` |
| Zoom: Zoom Out Vertically | `shift+g` | `view.zoom_out_vertical` | Reaper `pagedown`, Logic `cmd+up`, Pro Tools `cmd+shift+bracketleft` |
| Zoom: Zoom to Selection | `alt+s` | `view.zoom_time_selection` | Live `z`, Reaper `cmd+pageup`, Pro Tools `ctrl+alt+f` |
