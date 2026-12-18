"""Turn the saved Live 12 'Live Keyboard Shortcuts' manual page into data/sources/live-12-mac.json.

Usage: python3 -I make_source.py MANUAL_HTML OUT_JSON      (the HTML is untrusted data: it is only parsed)
       python3 -I make_source.py --selftest

Each row keeps the manual's Mac text and, when it describes key presses, the cleaned chords in the
order the manual lists them. Chord names follow docs/customizing.md.
"""
import html
import json
import re
import sys

MODS = {"Cmd": "cmd", "Shift": "shift", "Option": "alt", "Ctrl": "ctrl"}
# On a Mac the key the manual calls "Delete" is the Backspace key.
WORD_KEYS = {"Tab": "tab", "Enter": "enter", "Delete": "backspace", "Esc": "escape", "Space": "space",
             "Home": "home", "End": "end", "+": "plus", "-": "minus", ",": "comma", ".": "period",
             "/": "slash", "\\": "backslash", ";": "semicolon", "'": "quote", "`": "backquote",
             "=": "equal", "[": "bracketleft", "]": "bracketright"}
ARROWS = {"left": "left", "right": "right", "up": "up", "down": "down"}
MOUSE = re.compile(r"click|drag|scroll|hover|mouse|wheel|\bHold\b|\bType a value\b", re.I)
RANGE = re.compile(r"…|\.\.\.")


def key_token(tok):
    if tok in WORD_KEYS:
        return WORD_KEYS[tok]
    if re.fullmatch(r"F\d{1,2}", tok):
        return tok.lower()
    if re.fullmatch(r"[A-Z0-9]", tok):
        return tok.lower()
    return None


def parse_unit(words):
    """words: tokens of one alternative, e.g. ['Cmd','Shift','Z'] -> list of chord strings or None."""
    mods, rest = [], list(words)
    while rest and rest[0] in MODS:
        mods.append(MODS[rest.pop(0)])
    prefix = "+".join(mods)

    def chord(key):
        return f"{prefix}+{key}" if prefix else key

    if not rest:
        return None
    # "Page Up/Down keys", "Page Up/Down"
    if rest[:2] == ["Page", "Up/Down"] or rest[:2] == ["Page", "Up/Down"]:
        return [chord("pageup"), chord("pagedown")]
    # "up and down arrow keys", "right and left arrow key(s)", "left and right arrow keys"
    if len(rest) >= 3 and rest[1] == "and" and rest[0] in ARROWS and rest[2] in ARROWS and rest[3:4] == ["arrow"]:
        return [chord(ARROWS[rest[0]]), chord(ARROWS[rest[2]])]
    # "up arrow", "down arrow key"
    if len(rest) >= 2 and rest[0] in ARROWS and rest[1] == "arrow":
        return [chord(ARROWS[rest[0]])]
    # bare "arrow keys"
    if rest[:2] == ["arrow", "keys"]:
        return [chord(k) for k in ("left", "right", "up", "down")]
    # "Option + and Option -" is handled by the caller; "+ -" and ". ," pairs:
    if len(rest) == 1:
        k = key_token(rest[0])
        return [chord(k)] if k else None
    return None


def parse_mac_text(text):
    """Return (kind, chords) for the manual's Mac text."""
    text = text.strip()
    if not text:
        return "other", []
    if RANGE.search(text):
        return "range", []
    words = text.split()
    if all(w in MODS for w in words):
        return "modifier", []
    # Pairs written as two chords: "+ -", ". ,", "Option + and Option -"
    m = re.fullmatch(r"((?:(?:Cmd|Shift|Option|Ctrl) )*)([+\-.,]) (?:and )?((?:(?:Cmd|Shift|Option|Ctrl) )*)([+\-.,])", text)
    if m:
        out = []
        for mods, k in ((m.group(1), m.group(2)), (m.group(3), m.group(4))):
            unit = parse_unit(mods.split() + [k])
            out.extend(unit or [])
        return "keys", out
    chords, saw_mouse = [], False
    for alt in re.split(r"\s+or\s+", text):
        if MOUSE.search(alt):
            saw_mouse = True
            continue
        alt_words = [w for w in alt.split()]
        if "Function" in alt_words:  # the Fn key is not supported
            continue
        alt_words = [w for w in alt_words if w != "key"] if alt_words[-1:] == ["key"] else alt_words
        unit = parse_unit(alt_words)
        if unit:
            chords.extend(unit)
    if chords:
        return "keys", chords
    if saw_mouse or MOUSE.search(text):
        return "mouse", []
    return "other", []


def selftest():
    cases = {
        "Cmd Shift Z": ("keys", ["cmd+shift+z"]),
        "Ctrl Cmd F": ("keys", ["ctrl+cmd+f"]),
        "Tab": ("keys", ["tab"]),
        "Delete": ("keys", ["backspace"]),
        "Shift Tab or F12": ("keys", ["shift+tab", "f12"]),
        "Cmd Option B or Cmd Option 5": ("keys", ["cmd+alt+b", "cmd+alt+5"]),
        "Page Up/Down keys": ("keys", ["pageup", "pagedown"]),
        "Cmd Page Up/Down keys": ("keys", ["cmd+pageup", "cmd+pagedown"]),
        "Cmd left and right arrow keys": ("keys", ["cmd+left", "cmd+right"]),
        "up and down arrow keys": ("keys", ["up", "down"]),
        "right and left arrow keys": ("keys", ["right", "left"]),
        "Cmd right and left arrow keys": ("keys", ["cmd+right", "cmd+left"]),
        "Cmd right arrow": ("keys", ["cmd+right"]),
        "down arrow key or Enter": ("keys", ["down", "enter"]),
        "Home or Function left arrow key": ("keys", ["home"]),
        "Delete or double-click": ("keys", ["backspace"]),
        "+ -": ("keys", ["plus", "minus"]),
        ". ,": ("keys", ["period", "comma"]),
        "Option + and Option -": ("keys", ["alt+plus", "alt+minus"]),
        "arrow keys": ("keys", ["left", "right", "up", "down"]),
        "Cmd arrow keys": ("keys", ["cmd+left", "cmd+right", "cmd+up", "cmd+down"]),
        "F1 … F8": ("range", []),
        "Shift click": ("mouse", []),
        "Option drag": ("mouse", []),
        "Hold E then click to split, drag to move": ("mouse", []),
        "Cmd": ("modifier", []),
        "Cmd Option": ("modifier", []),
    }
    for text, want in cases.items():
        got = parse_mac_text(text)
        assert got == want, f"{text!r}: got {got}, want {want}"
    print(f"selftest ok ({len(cases)} cases)")


def parse_page(page):
    rows, section, seen = [], None, {}
    for m in re.finditer(r"<h[23][^>]*>(.*?)</h[23]>|<tr[^>]*>(.*?)</tr>", page, re.S):
        if m.group(1) is not None:
            section = re.sub(r"<[^>]+>", "", m.group(1)).strip()
            continue
        cells = [html.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", c))).strip()
                 for c in re.findall(r"<t[dh][^>]*>(.*?)</t[dh]>", m.group(2), re.S)]
        if len(cells) < 3 or not cells[0] or cells[0].lower() in ("function", "command"):
            continue
        kind, chords = parse_mac_text(cells[2])
        key = f"{section}|{cells[0]}"
        seen[key] = seen.get(key, 0) + 1
        if seen[key] > 1:
            key = f"{key} #{seen[key]}"
        rows.append({"key": key, "section": section, "function": cells[0], "mac_text": cells[2],
                     "kind": kind, "chords": chords})
    return rows


def main(src, out):
    rows = parse_page(open(src, encoding="utf8", errors="replace").read())
    doc = {"source": "https://www.ableton.com/en/live-manual/12/live-keyboard-shortcuts/ (Mac column)",
           "taken": "2026-12-18", "rows": rows}
    json.dump(doc, open(out, "w", encoding="utf8"), indent=1, ensure_ascii=False)
    open(out, "a").write("\n")
    kinds = {}
    for r in rows:
        kinds[r["kind"]] = kinds.get(r["kind"], 0) + 1
    print(len(rows), "rows", kinds)


if __name__ == "__main__":
    if sys.argv[1:] == ["--selftest"]:
        selftest()
    else:
        main(sys.argv[1], sys.argv[2])
