"""Bring the vocabulary, presets and Reaper export table in line with the decisions files.

Usage: python3 -I tools/coverage/sync.py
Idempotent. For every decided action it:
  * adds the action to data/actions.json if new (label from the source name, category = id prefix),
  * writes its binding in the preset of the DAW the decision came from (keys + note naming the source row),
  * adds an `unsupported` placeholder to the other complete preset if it has no entry yet,
  * adds the Reaper command id to data/export/reaper_actions.json.
Live, Reaper and Logic are wired in below. Every other DAW comes from data/coverage/daws.json (source table,
decisions file, preset path, metadata): add an entry there and it is built the same way as Logic.
Keys come from the source row (the `use`-th parseable shortcut), so the presets cannot disagree with the sources.
"""
import json
import os
import re
import sys

ROOT = __file__.rsplit("/tools/", 1)[0]


def load(rel):
    return json.load(open(f"{ROOT}/{rel}", encoding="utf8"))


def save(rel, doc):
    with open(f"{ROOT}/{rel}", "w", encoding="utf8") as f:
        json.dump(doc, f, indent=2, ensure_ascii=False)
        f.write("\n")


REAPER_MODS = [("Cmd+", "cmd"), ("Opt+", "alt"), ("Shift+", "shift"), ("Control+", "ctrl")]
REAPER_KEYS = {"Space": "space", "Return": "enter", "Tab": "tab", "Backspace": "backspace", "ESC": "escape",
               "Delete": "delete", "Home": "home", "End": "end", "Page Up": "pageup", "Page Down": "pagedown",
               "Insert": "insert", "Left": "left", "Right": "right", "Up": "up", "Down": "down", "-": "minus",
               "+": "plus", "=": "equal", ",": "comma", ".": "period", "/": "slash", "\\": "backslash",
               ";": "semicolon", "'": "quote", "`": "backquote", "[": "bracketleft", "]": "bracketright"}


def reaper_chord(text):
    mods, rest = [], text
    changed = True
    while changed:
        changed = False
        for prefix, name in REAPER_MODS:
            if rest.startswith(prefix):
                mods.append(name)
                rest = rest[len(prefix):]
                changed = True
    if rest in REAPER_KEYS:
        key = REAPER_KEYS[rest]
    elif re.fullmatch(r"[A-Za-z0-9]", rest) or re.fullmatch(r"F\d{1,2}", rest):
        key = rest.lower()
    else:
        return None
    return "+".join(mods + [key])


def label_from(name):
    return name.split(": ", 1)[1] if ": " in name else name


def main():
    vocab = load("data/actions.json")
    known = {a["id"] for a in vocab["actions"]}
    live = load("data/presets/ableton-live/macos.json")
    reaper = load("data/presets/reaper/macos.json")
    table = load("data/export/reaper_actions.json")
    src_r = {str(r["id"]): r for r in load("data/sources/reaper-7-86-main.json")["rows"]}
    src_l = {r["key"]: r for r in load("data/sources/live-12-mac.json")["rows"]}
    claimed = {}
    claimed_all = {}  # daw -> {action: deciding row} for Live and Logic
    # Rebuild from the decisions alone, so a changed or removed decision never leaves an old key behind.
    live["actions"], reaper["actions"], table["actions"] = {}, {}, {}

    def ensure_action(action, label):
        if action not in known:
            vocab["actions"].append({"id": action, "label": label, "category": action.split(".")[0]})
            known.add(action)
            return True
        return False

    def claim(action, daw, key):
        if action in claimed.get(daw, {}):
            raise SystemExit(f"{daw}: action {action} is decided by two rows: {claimed[daw][action]} and {key}")
        claimed.setdefault(daw, {})[action] = key

    for key, d in load("data/coverage/reaper.json")["decisions"].items():
        if "action" not in d:
            continue
        row, action = src_r[key], d["action"]
        claim(action, "reaper", key)
        parsed = [(s, reaper_chord(s)) for s in row["shortcuts"] if reaper_chord(s)]
        if d.get("use", 0) >= len(parsed):
            raise SystemExit(f"reaper {key}: use={d.get('use', 0)} but only {len(parsed)} parseable shortcut(s)")
        used, chord = parsed[d.get("use", 0)]
        others = [s for s in row["shortcuts"] if s != used]
        note = f"{row['name']} ({row['id']})" + (f"; also {', '.join(others)}" if others else "")
        ensure_action(action, d.get("label") or label_from(row["name"]))
        reaper["actions"][action] = {"keys": chord, "note": note}
        live["actions"].setdefault(action, {"unsupported": True, "note": "not decided yet"})
        # The export may use a better command than the one that has the default key.
        table["actions"][action] = d.get("reaper_command", row["id"])

    reaper_names = {str(r["id"]): r["name"] for r in src_r.values()}

    def apply_rows(daw, decisions_file, rows, preset, others):
        """One DAW's decided rows -> `preset`. `others` are (preset, 'no equivalent in X') pairs that get an
        `unsupported` entry for any action this DAW introduces."""
        claimed_here = claimed_all.setdefault(daw, {})
        all_rows = load(decisions_file)["decisions"]
        ordered = [(k, v) for k, v in all_rows.items() if not v.get("alias")] + [(k, v) for k, v in all_rows.items() if v.get("alias")]
        for key, d in ordered:
            if "action" not in d:
                continue
            row = rows[key]
            ids = [d["action"]] + d.get("also", [])
            if d.get("alias"):
                entry = preset["actions"].get(d["action"])
                if not entry or "keys" not in entry:
                    raise SystemExit(f"alias row {key}: {d['action']} has no {daw} binding yet (decide the main row first)")
                entry["note"] += f"; same function in another view: {key} ({row['mac_text']})"
                continue
            chords = row["chords"]
            if len(chords) < len(ids) or d.get("use", 0) >= len(chords):
                raise SystemExit(f"{key}: needs {len(ids)} chords, row has {chords}")
            for i, action in enumerate(ids):
                if action in claimed_here:
                    raise SystemExit(f"{daw}: action {action} is decided by two rows: {claimed_here[action]} and {key}")
                claimed_here[action] = key
                chord = chords[i] if len(ids) > 1 else chords[d.get("use", 0)]
                others_txt = [c for j, c in enumerate(chords) if len(ids) == 1 and j != d.get("use", 0)]
                note = key + (f"; also {', '.join(others_txt)}" if others_txt else "") + (f"; {d['doubt']}" if d.get("doubt") else "")
                label = d.get("label") or (row["function"] if i == 0 else f"{row['function']} ({action.split('.')[-1]})")
                is_new = ensure_action(action, label)
                entry = {"keys": chord, "note": note}
                if d.get("context"):
                    entry["context"] = d["context"]
                preset["actions"][action] = entry
                for other, why in others:
                    if is_new and action not in other["actions"]:
                        other["actions"][action] = {"unsupported": True, "note": why}
                if "reaper_command" in d and "keys" not in reaper["actions"].get(action, {}):
                    cmd = d["reaper_command"]
                    if table["actions"].get(action, cmd) != cmd:
                        raise SystemExit(f"export table has {action} = {table['actions'][action]}, {daw} row {key} says {cmd}")
                    reaper["actions"][action] = {"unsupported": True,
                        "note": f"no default key in Reaper; command {cmd}: {reaper_names[str(cmd)]}"}
                    table["actions"][action] = cmd

    apply_rows("Live", "data/coverage/live.json", src_l, live, [(reaper, "no equivalent in Reaper")])
    logic = load("data/presets/logic-pro/macos.json")
    logic["actions"] = {}
    logic["version"] = "unverified (Apple Logic Pro User Guide key command tables)"
    logic["note"] = ("Source: Apple Logic Pro User Guide, key command tables (support.apple.com/en-gb/guide/logicpro). "
                     "Generated from data/coverage/logic.json. Neither the keys nor app_ids are checked in the real app: Logic is not installed here.")
    src_g = {r["key"]: r for r in load("data/sources/logic-pro-mac.json")["rows"]}
    apply_rows("Logic", "data/coverage/logic.json", src_g, logic, [(live, "no equivalent in Live"), (reaper, "no equivalent in Reaper")])

    registry = []   # (entry from daws.json, its preset) for each DAW listed there
    for daw in load("data/coverage/daws.json")["daws"]:
        preset = {"daw": daw["id"], "version": daw["version"], "platform": daw["platform"],
                  "app_ids": daw["app_ids"], "note": daw["note"], "actions": {}}
        if daw.get("shift_fallback") is False:
            preset["shift_fallback"] = False   # a DAW that reads an added Shift as another shortcut
        rows = {r["key"]: r for r in load(daw["source"])["rows"]}
        earlier = [(live, "no equivalent in Live"), (reaper, "no equivalent in Reaper"), (logic, "no equivalent in Logic Pro")]
        earlier += [(p, f"no equivalent in {d['name']}") for d, p in registry]
        apply_rows(daw["name"], daw["decisions"], rows, preset, [(p, why) for p, why in earlier])
        for action, entry in daw.get("extra_keys", {}).items():   # keys the DAW has but its source does not list
            if action not in known or "keys" in preset["actions"].get(action, {}):
                raise SystemExit(f"{daw['id']}: extra key for {action}: unknown action, or the source already gives a key")
            preset["actions"][action] = dict(entry)
        registry.append((daw, preset))

    # An action nobody decides (for example after its rows were excluded) leaves the vocabulary, so no dead IDs stay.
    used = set(claimed.get("reaper", {})) | set().union(*claimed_all.values()) | set(load("data/coverage/reaper_extra_commands.json")["commands"])
    vocab["actions"] = [a for a in vocab["actions"] if a["id"] in used]
    known = {a["id"] for a in vocab["actions"]}
    for daw_preset in (live, reaper, logic, *[p for _, p in registry]):
        daw_preset["actions"] = {k: v for k, v in daw_preset["actions"].items() if k in known}

    for action, cmd in load("data/coverage/reaper_extra_commands.json")["commands"].items():
        if action not in known:
            raise SystemExit(f"reaper_extra_commands.json: unknown action {action}")
        if "keys" not in reaper["actions"].get(action, {}) and action not in table["actions"]:
            reaper["actions"][action] = {"unsupported": True,
                "note": f"no default key in Reaper; command {cmd}: {reaper_names[str(cmd)]}"}
            table["actions"][action] = cmd

    for action in sorted(known):
        logic["actions"].setdefault(action, {"unsupported": True, "note": "no keyboard shortcut for this in Apple's Logic Pro key-command tables"})
        live["actions"].setdefault(action, {"unsupported": True, "note": "not decided yet"})
        reaper["actions"].setdefault(action, {"unsupported": True, "note": "no equivalent in Reaper"})
        for daw, preset in registry:
            preset["actions"].setdefault(action, {"unsupported": True, "note": daw["no_key_note"]})

    if "--final" in sys.argv:
        for entry in live["actions"].values():
            if entry.get("note") == "not decided yet":
                entry["note"] = "no keyboard shortcut for this in the Live 12 manual"

    for preset in (reaper, live, logic, *[p for _, p in registry]):
        preset["actions"] = dict(sorted(preset["actions"].items()))  # stable file order
    save("data/actions.json", vocab)
    save("data/presets/reaper/macos.json", reaper)
    save("data/presets/ableton-live/macos.json", live)
    save("data/presets/logic-pro/macos.json", logic)
    for daw, preset in registry:
        os.makedirs(os.path.dirname(f"{ROOT}/{daw['preset']}"), exist_ok=True)
        save(daw["preset"], preset)
    table["actions"] = dict(sorted(table["actions"].items()))
    save("data/export/reaper_actions.json", table)
    print(f"{len(vocab['actions'])} actions in the vocabulary")
    conflicts = 0
    for name, preset in (("live", live), ("reaper", reaper), ("logic", logic), *[(d["id"], p) for d, p in registry]):
        by_chord = {}
        for action, e in preset["actions"].items():
            if "keys" in e:
                by_chord.setdefault((e["keys"], e.get("context")), []).append(action)
        for (chord, ctx), actions in sorted(by_chord.items(), key=lambda kv: (kv[0][0], str(kv[0][1]))):
            if len(actions) > 1:
                print(f"CONFLICT {name} {chord} [{ctx or 'global'}]: {', '.join(actions)}")
                conflicts += 1
    if conflicts:
        raise SystemExit(f"{conflicts} key conflict(s): give one action of each pair a context")


if __name__ == "__main__":
    main()
