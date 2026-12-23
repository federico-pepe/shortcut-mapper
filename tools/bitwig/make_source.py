"""Turn default-keys-6.1.10.txt (read from Bitwig's own Shortcuts page) into data/sources/bitwig-6-mac.json.

Usage: python3 -I tools/bitwig/make_source.py OUT.json
       python3 -I tools/bitwig/make_source.py --selftest

For another version, open Dashboard > Settings > Shortcuts with "Default keyboard mappings" and copy the page to a new file.
The [Text Editing] section is left out, because those keys only work while you type text.
"""
import json
import re
import sys

FILE = __file__.rsplit("/", 1)[0] + "/default-keys-6.1.10.txt"
KEYS = {"/": "slash", ".": "period", ",": "comma", "-": "minus", "+": "plus", "=": "equal", "`": "backquote",
        "page up": "pageup", "page down": "pagedown", "insert": "numenter", "numpad +": "numplus", "numpad -": "numminus", "numpad 0": "num0"}
NAMED = {"space", "enter", "tab", "escape", "backspace", "delete", "home", "end", "up", "down", "left", "right"}
ORDER = ["cmd", "ctrl", "alt", "shift"]


def chord(text):
    m = re.fullmatch(r"((?:(?:Cmd|Ctrl|Alt|Shift)\+)*)(.+)", text)
    mods, key = [x.lower() for x in m[1].split("+") if x], m[2].lower()
    name = KEYS.get(key) or (key if key in NAMED or re.fullmatch(r"[a-z0-9]|f\d{1,2}", key) else None)
    if name is None:
        raise SystemExit(f"cannot read the key {text!r}")
    return "+".join([x for x in ORDER if x in mods] + [name])


def build(text):
    rows, section = [], None
    for line in text.splitlines():
        if not line or line.startswith("#"):
            continue
        if line.startswith("["):
            section = line[1:-1]
            continue
        name, keys = line.split(" | ")
        chords = [chord(k) for k in keys.split(" ; ") if k not in ("...", "*")]   # the tool has no name for the key *
        rows.append({"key": f"{section}|{name}", "page": section, "function": name, "mac_text": keys, "kind": "keys" if chords else "other", "chords": chords})
    if len({r["key"] for r in rows}) != len(rows):
        raise SystemExit("two rows with the same name")
    return rows


def selftest():
    cases = {"Cmd++": "cmd+plus", "Shift+Alt+-": "alt+shift+minus", "Numpad +": "numplus", "Shift+Numpad -": "shift+numminus", "Page Up": "pageup",
             "Cmd+Shift+Alt+B": "cmd+alt+shift+b", "F9": "f9", "Alt+,": "alt+comma", "`": "backquote"}
    for text, want in cases.items():
        assert chord(text) == want, (text, chord(text))
    rows = build("# note\n[File]\nQuit | Cmd+Q ; Alt+F4\nMore | Up ; ...")
    assert [(r["key"], r["chords"]) for r in rows] == [("File|Quit", ["cmd+q", "alt+f4"]), ("File|More", ["up"])]
    print(f"selftest ok ({len(cases) + 1} cases)")


if __name__ == "__main__":
    if sys.argv[1:] == ["--selftest"]:
        selftest()
    elif len(sys.argv) == 2:
        with open(FILE, encoding="utf8") as f:
            rows = build(f.read())
        with open(sys.argv[1], "w", encoding="utf8") as f:
            json.dump({"source": "Bitwig Studio 6.1.10 for macOS, Settings > Shortcuts, Default keyboard mappings, read in the app on 2026-12-23", "rows": rows},
                      f, indent=1, ensure_ascii=False)
            f.write("\n")
        print(f"{len(rows)} rows")
    else:
        raise SystemExit(__doc__)
