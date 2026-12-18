"""Bring the vocabulary, presets and Reaper export table in line with the decisions files.

Usage: python3 -I tools/coverage/sync.py
Idempotent. For every decided action it:
  * adds the action to data/actions.json if new (label from the source name, category = id prefix),
  * writes its binding in the preset of the DAW the decision came from (keys + note naming the source row),
  * adds an `unsupported` placeholder to the other complete preset if it has no entry yet,
  * adds the Reaper command id to data/export/reaper_actions.json.
Keys come from the source row (the `use`-th parseable shortcut), so the presets cannot disagree with the sources.
"""
import json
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

    def ensure_action(action, label):
        if action not in known:
            vocab["actions"].append({"id": action, "label": label, "category": action.split(".")[0]})
            known.add(action)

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
        used, chord = parsed[d.get("use", 0)]
        others = [s for s in row["shortcuts"] if s != used]
        note = f"{row['name']} ({row['id']})" + (f"; also {', '.join(others)}" if others else "")
        ensure_action(action, d.get("label") or label_from(row["name"]))
        reaper["actions"][action] = {"keys": chord, "note": note}
        live["actions"].setdefault(action, {"unsupported": True, "note": "not decided yet"})
        if table["actions"].get(action, row["id"]) != row["id"]:
            raise SystemExit(f"export table has {action} = {table['actions'][action]}, decision says {row['id']}")
        table["actions"][action] = row["id"]

    # Live decisions are handled by the Live half (added with Task 5).
    live_decisions = load("data/coverage/live.json")["decisions"]
    if live_decisions:
        raise SystemExit("Live decisions exist: this script has no Live half yet")

    save("data/actions.json", vocab)
    save("data/presets/reaper/macos.json", reaper)
    save("data/presets/ableton-live/macos.json", live)
    table["actions"] = dict(sorted(table["actions"].items()))
    save("data/export/reaper_actions.json", table)
    print(f"{len(vocab['actions'])} actions in the vocabulary")


if __name__ == "__main__":
    main()
