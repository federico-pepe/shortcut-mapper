"""Turn the "Key Commands" page of the Reason 14 manual into data/sources/reason-14-mac.json.

Usage: python3 -I make_source.py PAGE.html OUT.json      (the page is only parsed)
       python3 -I make_source.py --selftest

A cell holds the Mac and the Windows keys: "[Command]/[Ctrl]+[N]" is Cmd+N on a Mac. The slash can stand between groups of
modifiers of the same size ("[Shift]+[Command]/[Shift]+[Ctrl]+[F]") or between whole keys ("[Command]+[?]/[F1]").
A cell with several keys for one function gives one row with several chords. "up/down" and "[1]...[0]" give a row per key.
"""
import collections
import json
import re
import sys
from html.parser import HTMLParser

MODS = {"command": "cmd", "cmd": "cmd", "option": "alt", "alt": "alt", "ctrl": "ctrl", "shift": "shift"}
KEYS = {"return": "enter", "spacebar": "space", "tab": "tab", "esc": "escape", "del": "delete", "delete": "delete",
        "backspace": "backspace", ",": "comma", ".": "period", "+": "plus", "–": "minus", "-": "minus",
        "up": "up", "down": "down", "left": "left", "right": "right"}
KEYPAD = {"enter": "numenter", "*": "nummultiply", "/": "numdivide", "+": "numplus", "-": "numminus", ",": "numdecimal"}
MOD = r"\[(?:Command|Cmd|Option|Alt|Ctrl|Shift)\]"
# Texts that the rules cannot read: a missing bracket, two decimal keys, and two keys with a remark.
FIXES = {"Command]/[Ctrl]+[F]": "[Command]/[Ctrl]+[F]", "[,]/[.] on numeric keypad": "numeric keypad [,]"}
SPLITS = {"[Z] (horizontal only), [Shift]+[Z] (horizontal and vertical)":
          [("[Z]", "horizontal only"), ("[Shift]+[Z]", "horizontal and vertical")]}
DIGITS = "1234567890"


def mac_side(text):
    """The text without the Windows keys."""
    def pair(m):
        mac, rest = re.findall(MOD, m.group(1)), re.findall(MOD, m.group(2))
        # "[Option]/[Alt]+[Shift] and up": one Mac key against one Windows key, and Shift belongs to both.
        return "+".join(mac + rest[len(mac):])
    text = re.sub(rf"({MOD}(?:\+{MOD})*)/({MOD}(?:\+{MOD})*)", pair, text)
    return re.sub(r"\]/\[[^\]]+\]$", "]", text)


def expand(text):
    """(Mac text, short name) for each function of a cell."""
    text = FIXES.get(text, text)
    if text in SPLITS:
        return SPLITS[text]
    text = mac_side(text).replace("and // ", "and ")
    if m := re.search(r"\[1\]\.\.\.\[0\]", text):
        return [(text[:m.start()] + f"[{d}]", d) for d in DIGITS]
    if m := re.search(r"(?:arrow )?(up/down|left/right)(?: arrow)? keys?", text, re.I):
        return [(text[:m.start()] + f"[{k}]", k) for k in m.group(1).lower().split("/")]
    text = re.sub(r"(?:arrow (up|down|left|right)|(up|down|left|right) arrow) key\.?", lambda m: f"[{m.group(1) or m.group(2)}]", text)
    return [(text, "")]


def parse_one(text):
    """The chord of one key text, or None."""
    text = text.strip().rstrip(".")
    pad = re.match(r"numeric keypad ", text, re.I)
    parts = re.findall(r"\[([^\]]+)\]", text)
    if not parts or re.sub(r"\[[^\]]+\]|numeric keypad|and|[+\s]", "", text, flags=re.I):
        return None
    *mods, last = [p.lower() for p in parts]
    if any(m not in MODS for m in mods):
        return None
    if pad:
        key = KEYPAD.get(last) or (f"num{last}" if re.fullmatch(r"\d", last) else None)
    else:
        key = KEYS.get(last) or (last if re.fullmatch(r"[a-z0-9]|f\d{1,2}", last) else None)
    mods = [MODS[m] for m in mods]
    return "+".join([m for m in ("cmd", "ctrl", "alt", "shift") if m in mods] + [key]) if key else None


def chords(text):
    return [parse_one(p) for p in re.split(r" or | // (?=Numeric)", text)]


class Page(HTMLParser):
    """The rows of the "Listing_1" tables. Each cell holds a layout table of its own."""

    def __init__(self):
        super().__init__()
        self.rows, self.section, self.depth, self.cell, self.head, self.skip = [], None, 0, None, None, 0

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == "table" and (self.depth or attrs.get("class") == "Listing_1"):
            self.depth += 1
        elif tag == "tr" and self.depth == 1:
            self.rows.append((self.section, []))
        elif tag == "td" and self.depth == 1:
            self.cell = []
        elif tag == "br" and self.cell is not None:
            self.cell.append(" // ")
        elif tag == "div" and not self.depth and attrs.get("class") in ("Subhead", "Paragraph"):
            self.head = []
        elif tag == "small":
            self.skip += 1

    def handle_endtag(self, tag):
        if tag == "table" and self.depth:
            self.depth -= 1
        elif tag == "td" and self.depth == 1 and self.cell is not None:
            self.rows[-1][1].append(" ".join("".join(self.cell).replace("\u00ad", "").split()))
            self.cell = None
        elif tag == "div" and self.head is not None:
            title, self.head = " ".join("".join(self.head).split()), None
            if re.search(r"(keyboard shortcuts|modifier keys)( (in|with) [^.]+)?$|^Arrow keys$", title) and len(title) < 60:
                self.section = title  # three of the headings have the style of normal text
        elif tag == "small":
            self.skip -= 1

    def handle_data(self, data):
        if self.skip:
            return
        if self.head is not None:
            self.head.append(data)
        elif self.cell is not None:
            self.cell.append(data)


def build(html):
    parser = Page()
    parser.feed(html)
    out = {}
    for section, cells in parser.rows:
        if len(cells) != 2 or "Function" in cells[0][:12] and "Key" in cells[1]:
            continue
        function, text = cells[0].replace(" // ", " ").rstrip(". #"), cells[1].strip()
        page = (section or "").replace("keyboard shortcuts in ", "").removesuffix(" keyboard shortcuts")
        if "modifier keys" in section:
            kind, parts = "mouse", [(text, "")]
        elif "(Windows only)" in function:
            kind, parts = "windows", [(text, "")]
        else:
            kind, parts = None, expand(text)
        for part, name in parts:
            found = [] if kind else chords(part)
            good = found and None not in found
            key = f"{page}|{function}" + (f" ({name})" if name else "")
            n = 2
            while key in out:
                key = re.sub(r" \[\d\]$", "", key) + f" [{n}]"
                n += 1
            out[key] = {"key": key, "page": page, "function": key.split("|", 1)[1], "mac_text": text,
                        "kind": kind or ("keys" if good else "other"), "chords": found if good else []}
    return list(out.values())


def selftest():
    cases = {"[F5]": ["f5"], "[Command]/[Ctrl]+[F3]": ["cmd+f3"], "[Shift]+[Command]/[Shift]+[Ctrl]+[F]": ["cmd+shift+f"],
             "[Command]+[Option]/[Shift]+[Ctrl]+[I]": ["cmd+alt+i"], "[Command]+[Q]": ["cmd+q"], "[Command]+[,]": ["cmd+comma"],
             "[Del] or [Backspace]": ["delete", "backspace"], "Command]/[Ctrl]+[F]": ["cmd+f"], "[Command]+[?]/[F1]": [None],
             "[Command]/[Ctrl]+[Del] or [Command]/[Ctrl]+[Backspace]": ["cmd+delete", "cmd+backspace"],
             "Numeric keypad [Enter]": ["numenter"], "[Shift]+[Return] or numeric keypad [0]": ["shift+enter", "num0"],
             "[,]/[.] on numeric keypad": ["numdecimal"], "[Command]/[Ctrl]+[Return] or numeric keypad [*]": ["cmd+enter", "nummultiply"],
             "[Option]/[Alt] and left arrow key. // Numeric keypad [1]": ["alt+left", "num1"], "[Command]/[Ctrl] and [P]": ["cmd+p"],
             "[Shift]+[Tab] or [Command]/[Ctrl]+[E]": ["shift+tab", "cmd+e"], "[L] or numeric keypad [/]": ["l", "numdivide"],
             "[Shift]+[Command]/[Shift]+[Ctrl] and up/down arrow keys": ["cmd+shift+up", "cmd+shift+down"],
             "[Option]/[Alt]+[Shift] and up arrow key": ["alt+shift+up"], "[Option]/[Alt] and arrow up key.": ["alt+up"],
             "[H] or [Command]/[Ctrl]+[+]": ["h", "cmd+plus"], "[Command]+[Option]/[Ctrl]+[Alt]+[–]": ["cmd+alt+minus"],
             "[Command]+[Option]+[Shift]/[Ctrl]+[Alt]+[Shift] and // up/down arrow keys": ["cmd+alt+shift+up", "cmd+alt+shift+down"],
             "[Shift]+[Cmd]/[Shift]+[Ctrl]+[C]": ["cmd+shift+c"], "Arrow left/right keys": ["left", "right"],
             "[Option]+[Command]/[Alt]+[Ctrl]+Arrow left/right keys": ["cmd+alt+left", "cmd+alt+right"], "[!]": [None],
             "[Command]/[Ctrl]+ up/down arrow keys": ["cmd+up", "cmd+down"], "[Return]/[Y]": ["enter"],
             "[Command]+[Option]/[Ctrl]+[Alt]+[1]...[0]": [f"cmd+alt+{d}" for d in DIGITS],
             "[Z] (horizontal only), [Shift]+[Z] (horizontal and vertical)": ["z", "shift+z"]}
    for text, want in cases.items():
        got = [c for part, _ in expand(text) for c in chords(part)]
        assert got == want, (text, got, want)
    inner = "<table><tr><td>\t</td><td><div>{}</div></td></tr></table>"
    row = "<tr><td>" + inner + "</td><td>" + inner + "</td></tr>"
    page = ('<div class="Subhead"><small>#</small>General keyboard shortcuts</div><table class="Listing_1">' + row.format("Function", "Key(s)")
            + row.format("Quit", "[Command]+[Q]") + row.format("Exit (Windows only)", "[Alt]+[F4]") + "</table>"
            '<div class="Paragraph">See also the modifier keys.</div>'
            '<div class="Paragraph"><small>#</small>Sequencer keyboard shortcuts in Audio Edit Mode</div><table class="Listing_1">'
            + row.format("Select Speaker tool", "[I]") + "</table>")
    got = [(r["key"], r["kind"], r["chords"]) for r in build(page)]
    assert got == [("General|Quit", "keys", ["cmd+q"]), ("General|Exit (Windows only)", "windows", []),
                   ("Sequencer Audio Edit Mode|Select Speaker tool", "keys", ["i"])], got
    print(f"selftest ok ({len(cases) + 1} cases)")


if __name__ == "__main__":
    if sys.argv[1:] == ["--selftest"]:
        selftest()
    elif len(sys.argv) == 3:
        with open(sys.argv[1], encoding="utf8") as f:
            rows = build(f.read())
        with open(sys.argv[2], "w", encoding="utf8") as f:
            json.dump({"source": "Reason Studios, Reason 14 Operation Manual, Key Commands (docs.reasonstudios.com, read 2026-12-25)", "rows": rows},
                      f, indent=1, ensure_ascii=False)
            f.write("\n")
        print(f"{len(rows)} rows: {dict(collections.Counter(r['kind'] for r in rows))}, {len({r['page'] for r in rows})} sections")
        for r in rows:
            if r["kind"] == "other":
                print(f"OTHER {r['key']}: {r['mac_text']!r}")
    else:
        raise SystemExit(__doc__)
