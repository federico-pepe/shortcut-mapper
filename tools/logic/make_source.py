"""Turn the saved Apple 'Logic Pro key command tables' pages into data/sources/logic-pro-mac.json.

Usage: python3 -I make_source.py PAGES_DIR OUT_JSON      (the HTML is untrusted data: it is only parsed)
       python3 -I make_source.py --selftest

PAGES_DIR holds the 28 saved pages, named <page id>.html. Each page has one table (Function | Key command).
A row keeps Apple's key text and, when it is a key press, the cleaned chord (names follow docs/customizing.md).
"""
import html.parser
import json
import os
import re
import sys

# Page ids in the order of Apple's "Key command tables" sidebar.
PAGES = ["lgcp02bf31b6", "lgcp3bc760d6", "lgcp665bbccc", "lgcp7afa650a", "lgcpe8314fe2", "lgcp205eef3d",
         "lgcp267f63a1", "lgcp771facc4", "lgcpb99be9c5", "lgcp221018cf", "lgcp2dc3f212", "lgcpbaed502c",
         "lgcpfa34642b", "lgcpe96f8c91", "lgcp359efbac", "lgcp07d08878", "lgcp1d6a34a9", "lgcp338f38f7",
         "lgcpfd2cc3d1", "lgcp9ee9193b", "lgcp9ade2ff5", "lgcp8142940c", "lgcp1a968d53", "lgcp4fe41fb3",
         "lgcp7e241e00", "lgcp0182c4e5", "lgcp52d803d7"]

MODS = {"Command": "cmd", "Control": "ctrl", "Option": "alt", "Shift": "shift"}
# Key words as Apple writes them (the part before the bracketed symbol).
KEYS = {"Space bar": "space", "Return": "enter", "Delete": "backspace", "Forward delete": "delete",
        "Forward Delete": "delete", "Tab": "tab", "Home": "home", "End": "end", "Page Up": "pageup",
        "Page Down": "pagedown", "Up Arrow": "up", "Down Arrow": "down", "Left Arrow": "left",
        "Right Arrow": "right", "Escape": "escape", "Comma": "comma", "Period": "period",
        "Hyphen": "minus", "Equal Sign": "equal", "Slash": "slash", "Backslash": "backslash",
        "Semicolon": "semicolon", "Apostrophe": "quote", "Grave Accent": "backquote",
        "Left Bracket": "bracketleft", "Right Bracket": "bracketright", "Plus": "plus"}
KEYPAD_MARK = "\U0001D356"  # 𝍖


def parse_key_text(text):
    """Return (kind, chords). kind is keys | keypad | none | other."""
    text = text.strip()
    if not text:
        return "none", []  # Apple lists the function but gives it no default key
    if text.startswith(KEYPAD_MARK):
        return "keypad", []
    text = re.sub(r"\s*\(when [^)]*\)\s*$", "", text)  # "(when Edit Chord dialog is open)"
    if re.fullmatch(r"(?:(?:Command|Control|Option|Shift)-)*Enter \(⌅\)", text):
        return "keypad", []  # Apple's Enter (⌅) is the numeric-keypad Enter
    mods = []
    rest = text
    while True:
        m = re.match(r"(Command|Control|Option|Shift)-(?=.)", rest)
        if not m:
            break
        mods.append(MODS[m.group(1)])
        rest = rest[m.end():]
    name = re.sub(r"\s*\([^)]*\)\s*$", "", rest).strip()  # drop the bracketed symbol: "Comma (,)" -> "Comma"
    if name in KEYS:
        key = KEYS[name]
    elif re.fullmatch(r"[A-Z0-9]", name):
        key = name.lower()
    elif re.fullmatch(r"F\d{1,2}", name):
        key = name.lower()
    else:
        return "other", []
    return "keys", ["+".join(mods + [key])]


class TableParser(html.parser.HTMLParser):
    def __init__(self):
        super().__init__()
        self.rows, self.label, self._cell, self._row = [], None, None, None

    def handle_starttag(self, tag, attrs):
        if tag == "table" and self.label is None:
            self.label = dict(attrs).get("aria-label")
        elif tag == "tr":
            self._row = []
        elif tag in ("td", "th"):
            self._cell = []

    def handle_endtag(self, tag):
        if tag in ("td", "th") and self._cell is not None:
            self._row.append(" ".join("".join(self._cell).split()))
            self._cell = None
        elif tag == "tr" and self._row:
            self.rows.append(self._row)
            self._row = None

    def handle_data(self, data):
        if self._cell is not None:
            self._cell.append(data)


def build(pages_dir):
    rows, seen = [], set()
    for pid in PAGES:
        p = TableParser()
        p.feed(open(os.path.join(pages_dir, pid + ".html"), encoding="utf8", errors="replace").read())
        page = re.sub(r"^Table\.\s*|\s*key commands$", "", p.label or "").strip()
        if not page:
            raise SystemExit(f"{pid}: no table label")
        for r in p.rows[1:]:
            if len(r) != 2:
                raise SystemExit(f"{pid}: odd row {r}")
            function, text = r
            key = f"{page}|{function}"
            n = 2
            while key in seen:
                key = f"{page}|{function} ({n})"
                n += 1
            seen.add(key)
            kind, chords = parse_key_text(text)
            rows.append({"key": key, "page": page, "function": function, "mac_text": text, "kind": kind,
                         "chords": chords})
    return rows


def selftest():
    cases = {
        "R": ("keys", ["r"]),
        "Space bar": ("keys", ["space"]),
        "Command-Period (.)": ("keys", ["cmd+period"]),
        "Return (↩)": ("keys", ["enter"]),
        "Control-Option-Command-Forward Delete (⌦)": ("keys", ["ctrl+alt+cmd+delete"]),
        "Control-Delete (⌫)": ("keys", ["ctrl+backspace"]),
        "Shift-Up Arrow (↑)": ("keys", ["shift+up"]),
        "Option-Shift-Space bar": ("keys", ["alt+shift+space"]),
        "Tab (when Edit Chord dialog is open)": ("keys", ["tab"]),
        "Command-Hyphen (-)": ("keys", ["cmd+minus"]),
        "Option-Grave Accent (`)": ("keys", ["alt+backquote"]),
        "Control-Shift-Command-1": ("keys", ["ctrl+shift+cmd+1"]),
        "Shift-Page Up (⇞)": ("keys", ["shift+pageup"]),
        "𝍖 Enter (⌅)": ("keypad", []),
        "Shift-Enter (⌅)": ("keypad", []),
        "𝍖 Control-0": ("keypad", []),
        "": ("none", []),
        "Click and drag": ("other", []),
    }
    for text, want in cases.items():
        got = parse_key_text(text)
        assert got == want, f"{text!r}: {got} != {want}"
    print(f"selftest ok ({len(cases)} cases)")


if __name__ == "__main__":
    if sys.argv[1:] == ["--selftest"]:
        selftest()
    elif len(sys.argv) == 3:
        rows = build(sys.argv[1])
        with open(sys.argv[2], "w", encoding="utf8") as f:
            json.dump({"source": "Apple Logic Pro User Guide, Key command tables (support.apple.com/en-gb/guide/logicpro)",
                       "rows": rows}, f, indent=1, ensure_ascii=False)
            f.write("\n")
        kinds = {}
        for r in rows:
            kinds[r["kind"]] = kinds.get(r["kind"], 0) + 1
        print(f"{len(rows)} rows: {kinds}")
        for r in rows:
            if r["kind"] == "other":
                print(f"OTHER {r['key']}: {r['mac_text']!r}")
    else:
        raise SystemExit(__doc__)
