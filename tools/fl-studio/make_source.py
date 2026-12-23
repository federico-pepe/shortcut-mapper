"""Turn the "Keyboard & Mouse Shortcuts" page of the FL Studio manual into data/sources/fl-studio-mac.json.

Usage: python3 -I make_source.py PAGE.htm OUT.json      (the page is only parsed)
       python3 -I make_source.py --selftest

The page shows both systems in one text: "Ctrl/Cmd" is Command on a Mac and "Alt/Opt" is Option. Its own table says that
Delete is fn+delete and Insert is fn+return on a Mac. fn+return is the Enter key of the keypad for an app.
A text with two keys ("Up-Arrow/Down-Arrow") or a range ("1 to 3") becomes one row per key.
"""
import collections
import json
import re
import sys
from html.parser import HTMLParser

KEYS = {"space": "space", "tab": "tab", "enter": "enter", "return": "enter", "esc": "escape", "backspace": "backspace",
        "del": "delete", "delete": "delete", "ins": "numenter", "insert": "numenter", "insert key": "numenter", "home": "home",
        "page up": "pageup", "pgup": "pageup", "page down": "pagedown", "pgdown": "pagedown",
        "up-arrow": "up", "down-arrow": "down", "left-arrow": "left", "right-arrow": "right", "l-arrow": "left", "r-arrow": "right",
        "* (numpad)": "nummultiply", "/ (numpad)": "numdivide", "0 (numpad)": "num0", "0 (zero)": "0"}
PAIRS = {"up-arrow/down-arrow": ("up-arrow", "down-arrow"), "up/down-arrow": ("up-arrow", "down-arrow"),
         "arrow up/down": ("up-arrow", "down-arrow"), "left-arrow/right-arrow": ("left-arrow", "right-arrow"),
         "l-arrow/r-arrow": ("l-arrow", "r-arrow"), "pgup/pgdown": ("pgup", "pgdown"), "page up/page down": ("page up", "page down")}
MAC_TEXT = {"Ctrl+Enter/Cmd+Return": "Cmd+Return", "Ctrl+Q/Cmd+Opt+Q": "Cmd+Opt+Q", "Ctrl+Enter/Ctrl+Return": "Control+Return",
            "Enter/Return": "Return"}
MODS = {"Ctrl/Cmd": "cmd", "Cmd": "cmd", "Alt/Opt": "alt", "Opt": "alt", "Shift": "shift", "Control": "ctrl"}
MOUSE = re.compile(r"click|wheel|\bdrag\b|draw tool \+", re.I)
MODIFIER = re.compile(r"(Left-|Right-)?(Alt/Opt|Alt|Shift)|Alt/Opt\+Right-Shift")


def expand(text, numpad):
    """The single key texts of a cell, each with a short name when there is more than one."""
    head, sep, last = MAC_TEXT.get(text, text).replace(" + ", "+").rpartition("+")
    if not last:  # the "+" key itself
        head, sep, last = "", "", "+"
    if pair := PAIRS.get(last.lower()):
        return [(head + sep + k, k) for k in pair]
    number = last.replace("Number-Pad ", "")
    numbers = {"1..9": "123456789", "1..9,0": "1234567890", "1...9, 0": "1234567890", "0,1..9": "0123456789",
               "1 to 3": "123", "2-6": "23456"}.get(number)
    if numbers:
        pad = "NumPad " if numpad or number != last else ""
        return [(head + sep + pad + n, n) for n in numbers]
    if numpad and re.fullmatch(r"[+-]", last):
        return [(head + sep + "NumPad " + last, "")]
    return [(head + sep + last, "")]


def parse_one(text):
    """The chord of one key text, or None."""
    m = re.fullmatch(r"((?:[^+]+\+)*)(.+)", text)
    mods = [MODS.get(p) for p in m.group(1).split("+")[:-1]]
    last = m.group(2)
    if None in mods:
        return None
    if p := re.fullmatch(r"NumPad ([0-9+-])", last):
        key = {"+": "numplus", "-": "numminus"}.get(p.group(1)) or f"num{p.group(1)}"
    else:
        key = KEYS.get(last.lower()) or (last.lower() if re.fullmatch(r"[A-Z0-9]|F\d{1,2}", last) else None)
    return "+".join([m for m in ("cmd", "ctrl", "alt", "shift") if m in mods] + [key]) if key else None


class Tables(HTMLParser):
    """The cells of every table row."""

    def __init__(self):
        super().__init__()
        self.rows, self.cell = [], None

    def handle_starttag(self, tag, attrs):
        if tag == "tr":
            self.rows.append([])
        elif tag in ("td", "th"):
            self.cell = []

    def handle_endtag(self, tag):
        if tag in ("td", "th") and self.cell is not None and self.rows:
            self.rows[-1].append(" ".join("".join(self.cell).split()))
            self.cell = None

    def handle_data(self, data):
        if self.cell is not None:
            self.cell.append(data)


def build(html):
    parser = Tables()
    parser.feed(html)
    out, section = {}, None
    for cells in parser.rows:
        if cells and cells[0] == "Keys/Action":
            section = re.sub(r" (action|Commands)$", "", cells[1])
            continue
        if section is None or len(cells) != 2 or not cells[0]:
            continue
        text, function = cells
        if MOUSE.search(text) or MODIFIER.fullmatch(text):
            parts = [(text, "")]
            kind = "mouse" if MOUSE.search(text) else "modifier"
        else:
            parts, kind = expand(text, "(Numpad)" in section), None
        for part, name in parts:
            chord = None if kind else parse_one(part)
            key = f"{section}|{function}" + (f" ({name})" if name else "")
            if key in out:
                key += f" [{text}]"
            if key in out:
                raise SystemExit(f"two rows named {key}")
            out[key] = {"key": key, "page": section, "function": key.split("|", 1)[1], "mac_text": text,
                        "kind": kind or ("keys" if chord else "other"), "chords": [chord] if chord else []}
    return list(out.values())


def selftest():
    cases = {"Ctrl/Cmd+Alt/Opt+Z": ["cmd+alt+z"], "Ctrl+Enter/Cmd+Return": ["cmd+enter"], "Ctrl+Enter/Ctrl+Return": ["ctrl+enter"],
             "Shift + 1 to 3": ["shift+1", "shift+2", "shift+3"], "Shift + 0 (zero)": ["shift+0"], "* (NumPad)": ["nummultiply"],
             "Shift+Ctrl/Cmd+Up-Arrow/Down-Arrow": ["cmd+shift+up", "cmd+shift+down"], "PgUp/PgDown": ["pageup", "pagedown"],
             "Ctrl/Cmd+Del": ["cmd+delete"], "Insert Key": ["numenter"], "F12": ["f12"], "Ctrl+Q/Cmd+Opt+Q": ["cmd+alt+q"],
             "Alt/Opt+Number-Pad 2-6": ["alt+num2", "alt+num3", "alt+num4", "alt+num5", "alt+num6"], "Alt/Opt+/*": [None],
             "Shift+Up/Down-Arrow": ["shift+up", "shift+down"], "Alt/Opt+Arrow keys": [None], "Alt/Opt+F4": ["alt+f4"]}
    for text, want in cases.items():
        got = [parse_one(p) for p, _ in expand(text, False)]
        assert got == want, (text, got)
    assert [parse_one(p) for t in ("1..9", "+", "-") for p, _ in expand(t, True)][-3:] == ["num9", "numplus", "numminus"]
    page = ("<table><tr><th>Keys/Action</th><th>Playlist action</th></tr><tr><td><span>Ctrl/Cmd+A</span></td><td>Select All</td></tr>"
            "<tr><td>Right-Click</td><td>Delete</td></tr></table>")
    assert [(r["key"], r["kind"], r["chords"]) for r in build(page)] == [("Playlist|Select All", "keys", ["cmd+a"]), ("Playlist|Delete", "mouse", [])]
    print(f"selftest ok ({len(cases) + 2} cases)")


if __name__ == "__main__":
    if sys.argv[1:] == ["--selftest"]:
        selftest()
    elif len(sys.argv) == 3:
        with open(sys.argv[1], encoding="utf8") as f:
            rows = build(f.read())
        with open(sys.argv[2], "w", encoding="utf8") as f:
            json.dump({"source": "Image-Line, FL Studio online manual, Keyboard & Mouse Shortcuts (image-line.com, read 2026-12-23)", "rows": rows},
                      f, indent=1, ensure_ascii=False)
            f.write("\n")
        print(f"{len(rows)} rows: {dict(collections.Counter(r['kind'] for r in rows))}, {len({r['page'] for r in rows})} sections")
        for r in rows:
            if r["kind"] == "other":
                print(f"OTHER {r['key']}: {r['mac_text']!r}")
    else:
        raise SystemExit(__doc__)
