"""Turn Fender's "Fender Studio Pro 8 Key Shortcuts" sheet into data/sources/studio-pro-8-mac.json.

Usage: python3 -I make_source.py PAGE2.tsv PAGE1.tsv OUT.json     (from tools/pdf/columns.swift, see tools/README.md; they are only parsed)
       python3 -I make_source.py --selftest

The sheet shows Windows keys and says "Ctrl on PC = Cmd on Mac, Alt on PC = Option/Alt on Mac". `mac_text` keeps the
sheet's own text. Studio Pro's online manual shows both systems, so it wins where the two differ (MANUAL below).
"""
import collections
import json
import re
import sys

MODS = {"Ctrl": "cmd", "Alt": "alt", "Shift": "shift"}
# The arrows are pictures from a symbol font (U+F060, U+F061). Return is the main key and Enter the one on the keypad.
KEYS = {"Space": "space", "Tab": "tab", "Return": "enter", "Enter": "numenter", "\uf060": "left", "\uf061": "right",
        "[": "bracketleft", "]": "bracketright", "{": "shift+bracketleft", "}": "shift+bracketright", ".": "period",
        "NumPad*": "nummultiply", "NumPad/": "numdivide", "NumPad+": "numplus", "NumPad-": "numminus", "NumPad,": "numdecimal",
        **{f"NumPad{n}": f"num{n}" for n in range(10)}}
MANUAL_URL = "fenderstudiopromanual.fender.com, version 8.2"
# Key texts copied from the online manual (read 2026-12-23): row -> (text, chords, manual page).
# A row that is also on the sheet replaces the sheet's key. "[Win]/[Mac]" as in the manual.
MANUAL = {
    "Edit|Delete": ("[Backspace] or [Delete]", ["backspace", "delete"], "Arrange View Mouse Tools"),
    "Marker|Insert": ("[Y]", ["y"], "Using the Marker Track"),
    "Marker|Insert Named": ("[Shift]+[Y]", ["shift+y"], "Using the Marker Track"),
    "Edit|Select from Start to Event": ("[Alt]/[Option]+[Shift]+[Home]", ["alt+shift+home"], "Arrange View Mouse Tools"),
    "Edit|Select from Start to Event on Track": ("[Shift]+[Home]", ["shift+home"], "Arrange View Mouse Tools"),
    "Edit|Select from Event to End": ("[Alt]/[Option]+[Shift]+[End]", ["alt+shift+end"], "Arrange View Mouse Tools"),
    "Edit|Select from Event to End on Track": ("[Shift]+[End]", ["shift+end"], "Arrange View Mouse Tools"),
    "Transport|Precount": ("[Shift] + [C]", ["shift+c"], "Activating Recording"),
    "Transport|Recall Retrospective Recording": ("[Shift]+[NumPad*]", ["shift+nummultiply"], "Retrospective Record"),
    "Transport|Loop Follows Selection": ("[Alt]/[Option]+[Ctrl]/[Cmd]+[P]", ["cmd+alt+p"], "Common Editing Actions"),
    "Transport|Enable Play Start Marker": ("[Alt]/[Option]+[P]", ["alt+p"], "Common Editing Actions"),
    "Transport|Return to Start on Stop": ("[Alt]/[Option]+[Num Pad 0]", ["alt+num0"], "Common Editing Actions"),
    # The manual gives no Mac key for Ctrl here, so the chord is not clear.
    "Console|Locate Channel": ("[Ctrl]+[Alt]/[Option]+[C]", [], "The Console"),
    "Track|Locate Track": ("[Ctrl]+[Alt]/[Option]+[T]", [], "Key Commands"),
    "Console|Recall Scene": ("[Ctrl]+[Alt]/[Option]+[S]", [], "The Console"),
    "Marker|Recall Marker": ("[Ctrl]+[Alt]/[Option]+[M]", [], "Using the Marker Track"),
}


def parse_key_text(text):
    """The chord of a key text of the sheet, or None for a text that is not one key press."""
    parts = [p.strip() for p in re.split(r"\s\+\s", text.replace("Al t", "Alt").replace("Numpad", "NumPad"))]
    if any(p not in MODS for p in parts[:-1]):
        return None
    last = parts[-1]
    key = KEYS.get(last) or (last.lower() if re.fullmatch(r"[A-Z0-9]|F\d{1,2}", last) else None)
    if not key:
        return None
    mods = [MODS[p] for p in parts[:-1]]
    return "+".join([m for m in ("cmd", "alt", "shift") if m in mods or key.startswith(m + "+")] + [key.split("+")[-1]])


def read_page(lines):
    """[section, function, key text] rows. Function columns are even, their key columns are the next ones."""
    cells = collections.defaultdict(list)
    for line in lines:
        _, col, _, top, text = line.rstrip("\n").split("\t")
        cells[int(col)].append((float(top), text))
    rows = []
    for col in sorted(c for c in cells if c % 2 == 0):
        keys = dict(cells.get(col + 1, []))
        section = None  # every column starts with a heading or the yellow box
        for top, text in sorted(cells[col]):
            near = sorted((t for t in keys if abs(t - top) < 5), key=lambda t: abs(t - top))
            if text.startswith("■") or section is None:  # a heading or the yellow box, which can reach into the key column
                if text.startswith("■"):
                    section = re.sub(r" ?\(contin.*", "", text.lstrip("■ "))
                for t in near:
                    keys.pop(t)
            elif near:
                rows.append([section, text, keys.pop(near[0])])
            else:
                raise SystemExit(f"function without a key text: {text}")
        if keys:
            raise SystemExit(f"key texts without a function: {list(keys.values())}")
    return rows


def build(rows):
    out = {}
    for section, function, text in rows:
        key = f"{section}|{function}"
        if key in out:
            raise SystemExit(f"two rows named {key}")
        chord = parse_key_text(text)
        out[key] = {"key": key, "page": section, "function": function, "mac_text": text,
                    "kind": "keys" if chord else "other", "chords": [chord] if chord else []}
    for key, (text, chords, page) in MANUAL.items():
        section, function = key.split("|")
        detail = f"Key from the online manual, page \"{page}\" ({MANUAL_URL})."
        if key in out:
            detail += f" The sheet says {out[key]['mac_text']!r}."
        out[key] = {"key": key, "page": section, "function": function, "mac_text": text,
                    "kind": "keys" if chords else "other", "chords": chords, "detail": detail}
    return list(out.values())


def selftest():
    cases = {"X": "x", "Shift + X": "shift+x", "Ctrl + Shift + Alt + S": "cmd+alt+shift+s", "Shift + Al t + NumPad+": "alt+shift+numplus",
             "Alt + \uf061": "alt+right", "}": "shift+bracketright", "[": "bracketleft", "Enter": "numenter", "Alt + Return": "alt+enter",
             "NumPad,": "numdecimal", "Ctrl + Numpad0": "cmd+num0", "Ctrl + .": "cmd+period", "Alt + F1": "alt+f1", "0": "0",
             "Ins": None, "Alt +": None, "Ctrl + click": None}
    for text, want in cases.items():
        assert parse_key_text(text) == want, (text, parse_key_text(text))
    page = ["2\t0\t28\t26\t■Audio", "2\t0\t28\t42\tNormalize", "2\t1\t113\t42.4\tAlt + N", "2\t2\t206\t30\tCtrl on PC = Cmd on Mac",
            "2\t2\t206\t70\t■ Edit", "2\t2\t206\t90\tCut", "2\t3\t292\t90\tCtrl + X"]
    assert read_page(page) == [["Audio", "Normalize", "Alt + N"], ["Edit", "Cut", "Ctrl + X"]]
    print(f"selftest ok ({len(cases) + 1} cases)")


if __name__ == "__main__":
    if sys.argv[1:] == ["--selftest"]:
        selftest()
    elif len(sys.argv) == 4:
        rows = []
        for path in sys.argv[1:3]:
            with open(path, encoding="utf8") as f:
                rows += read_page(f.read().splitlines())
        rows = build(rows)
        with open(sys.argv[3], "w", encoding="utf8") as f:
            json.dump({"source": "Fender, Fender Studio Pro 8 Key Shortcuts (PDF of 2026-01-06, fmicassets.com); keys named in `detail` come from the online manual, " + MANUAL_URL,
                       "rows": rows}, f, indent=1, ensure_ascii=False)
            f.write("\n")
        print(f"{len(rows)} rows: {dict(collections.Counter(r['kind'] for r in rows))}, {len({r['page'] for r in rows})} sections")
        for r in rows:
            if r["kind"] == "other":
                print(f"OTHER {r['key']}: {r['mac_text']!r}")
    else:
        raise SystemExit(__doc__)
