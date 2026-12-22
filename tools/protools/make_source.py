"""Build data/sources/pro-tools-2025.6-mac.json from the Avid "Pro Tools Shortcuts Guide" PDF.

Usage:
  swift tools/protools/pdf_lines.swift GUIDE.pdf 9 10 > t.tsv
  swift tools/protools/pdf_lines.swift GUIDE.pdf 26 58 >> t.tsv
  swift tools/protools/pdf_lines.swift GUIDE.pdf 9 58 WIDE > h.tsv
  python3 -I tools/protools/make_source.py t.tsv h.tsv OUT.json
  python3 -I tools/protools/make_source.py --selftest

The guide is untrusted data: only its text is read. PDF pages 9, 10 and 26 to 58 are the global shortcuts, the
Dashboard, the Edit and Mix windows and the menus (printed pages 3, 4 and 20 to 52). A printed page number is the
PDF page minus 6. See docs/superpowers/specs/2026-12-22-pro-tools-design.md for what is left out and why.

Each row keeps Avid's Mac and Windows text. When the Mac text is key presses, the chords come in the order the
guide lists them. A cell that holds a key and a mouse alternative keeps the key. A cell the cleaner does not
understand is `other` with no chords: it never guesses.
"""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rows as table_reader  # noqa: E402

PRINTED_OFFSET = 6
MODS = {"Command": "cmd", "Control": "ctrl", "Option": "alt", "Shift": "shift"}
MOD_ORDER = ["cmd", "ctrl", "alt", "shift"]
# Avid's own typing mistakes, checked against the same key in the Windows column or in another row.
TYPOS = {"Shfit": "Shift", "Optiom": "Option"}
# A whole cell that has a stray character (the Pre/Post-Roll menu row ends in a quote mark).
CELL_TYPOS = {"Command+K'": "Command+K"}
# A key name, spelled as Avid writes it, and the name we use.
KEYS = {
    "Spacebar": "space", "Return": "return", "Tab": "tab", "Delete": "backspace", "Backspace": "backspace",
    "Escape": "escape", "Home": "home", "End": "end", "Page Up": "pageup", "Page Down": "pagedown",
    "Up Arrow": "up", "Down Arrow": "down", "Left Arrow": "left", "Right Arrow": "right",
    "Period": "period", "Comma": "comma", "Backslash": "backslash", "Slash": "slash", "Semicolon": "semicolon",
    "Equal": "equal", "Minus": "minus", "Plus": "plus", "Quote": "quote",
}
PUNCT = {";": "semicolon", "[": "bracketleft", "]": "bracketright", "\\": "backslash", "=": "equal",
         "'": "quote", ",": "comma", ".": "period", "/": "slash", "-": "minus"}
# Words in a cell that mean "not a plain key press".
NOT_A_KEY = re.compile(
    r"click|drag|\bHold\b|\bPress\b|\bthen\b|button|switch|controls|applicable|preset number|Memory Location|"
    r"number key|Trimmer|located above|repeatedly|while trimming|For example|\bnumber\b|\bfn\b", re.I)


def printed(pdf_page):
    return pdf_page - PRINTED_OFFSET


def normalize(text):
    """Make Avid's spelling of keys regular, so that a combination is words joined by +."""
    t = text.replace("\u2019", "'").replace("\u2018", "'").replace("\u2013", "-").replace("\u2212", "-")
    for bad, good in TYPOS.items():
        t = t.replace(bad, good)
    t = CELL_TYPOS.get(t, t)
    t = t.replace("Escape (Esc) key", "Escape")
    for word, ch in (("Period", "."), ("Comma", ","), ("Backslash", "\\"), ("Forward Slash", "/"), ("Slash", "/"),
                     ("Semicolon", ";"), ("Equals", "="), ("Equal", "="), ("Minus", "-"), ("Hyphen", "-"),
                     ("Plus", "+"), ("Apostrophe", "'"), ("Asterisk", "*")):
        t = re.sub(rf"{word} \({re.escape(ch)}\)", word.replace("Forward ", "").replace("Equals", "Equal")
                   .replace("Hyphen", "Minus").replace("Apostrophe", "Quote").replace("Asterisk", "Asterisk"), t)
    t = re.sub(r"\b(Minus|Plus|Period|Comma|Quote|Equal|Slash|Backslash|Semicolon) keys?\b", r"\1", t)
    t = t.replace("Plus/Minus (+/-) keys", "Plus/Minus").replace("Plus/Minus (+/-)", "Plus/Minus")
    t = re.sub(r",\s*\(comma\)", "Comma", t)
    t = re.sub(r"\.\s*\(period\)", "Period", t)
    t = re.sub(r"\+\s+", "+", t)                                  # "Command+ ]" -> "Command+]"
    t = re.sub(r"((?:[A-Za-z]+\+)+)\[ or \]", r"\1[ or \1]", t)   # "Command+Option+[ or ]"
    t = re.sub(r"((?:[A-Za-z]+\+)+)\] or \[", r"\1] or \1[", t)
    t = re.sub(r"((?:[A-Za-z]+\+)+)(Left|Right|Up|Down) [Aa]rrow or (Left|Right|Up|Down) [Aa]rrow", r"\1\2 Arrow/\3 Arrow", t)
    t = re.sub(r"(Left|Right|Up|Down)/(Left|Right|Up|Down) Arrows?( keys?)?", r"\1 Arrow/\2 Arrow", t)
    t = re.sub(r"(Left|Right|Up|Down) Arrow keys?", r"\1 Arrow", t)
    t = re.sub(r"(Left|Right|Up|Down) arrow", r"\1 Arrow", t)
    t = re.sub(r"Page Up/Down", "Page Up/Page Down", t)
    t = re.sub(r"Home/End", "Home/End", t)
    return t


def split_alternatives(text):
    """Cut a cell at ', or', 'or', ',' and 'and', outside brackets of any kind."""
    parts, depth, cur = [], 0, ""
    for ch in text:
        depth += ch == "("
        depth -= ch == ")"
        cur += ch
    # Take out the parentheses first: they hold conditions such as "(on numeric keypad)".
    tokens = re.split(r"(\([^)]*\))", text)
    flat = ""
    notes = []
    for tok in tokens:
        if tok.startswith("("):
            notes.append(tok[1:-1])
            flat += "\u0001" + str(len(notes) - 1) + "\u0001"
        else:
            flat += tok
    pieces = re.split(r",\s*or\s+|\s+or\s+|,\s+|\s+and\s+|(?<=\u0001)\s+(?=fn\+)|/(?=(?:Command|Control|Option|Shift)\+)", flat)
    out = []
    for p in pieces:
        p = p.strip()
        if not p:
            continue
        out.append(re.sub("\u0001(\\d+)\u0001", lambda m: "(" + notes[int(m.group(1))] + ")", p))
    return out


def expand_pairs(alt):
    """'Left Arrow/Right Arrow' and 'Command+Plus/Minus' give two alternatives with the same modifiers."""
    m = re.fullmatch(r"((?:(?:Command|Control|Option|Shift)\+)*)(.+)", alt)
    if not m:
        return [alt]
    prefix, rest = m.groups()
    if "/" in rest and rest not in ("/",):
        parts = rest.split("/")
        if len(parts) == 2 and all(p for p in parts) and not re.search(r"(Command|Control|Option|Shift)\+", rest):
            return [prefix + p for p in parts]
    return [alt]


def key_name(tok):
    if tok in KEYS:
        return KEYS[tok]
    if re.fullmatch(r"F([1-9]|1[0-2])", tok):
        return tok.lower()
    if re.fullmatch(r"[A-Za-z0-9]", tok):
        return tok.lower()
    if tok == "0 (zero)":
        return "0"
    return PUNCT.get(tok)


def parse_combo(alt):
    """'Command+Shift+L' -> 'cmd+shift+l'. None when the text is not exactly one key combination."""
    alt = re.sub(r"\s*\((?:zero)\)", "", alt).replace("0 (zero)", "0")
    toks = alt.split("+")
    if alt.endswith("++"):               # a bare plus key
        toks = alt[:-2].split("+") + ["+"]
    mods, key = toks[:-1], toks[-1].strip()
    if not mods and False:
        return None
    seen = []
    for m in mods:
        if m not in MODS:
            return None
        seen.append(MODS[m])
    k = key_name(key)
    if k is None:
        return None
    if k == "return":
        k = "enter"
    chord = [m for m in MOD_ORDER if m in seen] + [k]
    if len(set(seen)) != len(seen):
        return None
    return "+".join(chord)


def clean_keys(mac_text):
    """Return (kind, chords, system_conflict, ignored).

    kind is keys, keypad, focus, mouse or other. ignored lists the alternatives that are not chords."""
    text = mac_text.strip()
    star = text.endswith("*")
    text = text.rstrip("*").strip()
    chords, ignored, unknown = [], [], []
    saw_keypad = saw_focus = saw_mouse = saw_then = saw_together = False
    for alt in split_alternatives(normalize(text)):
        low = alt.lower()
        if low.startswith("then "):        # "Return, then press Command+A" is a key sequence
            saw_then = True
            ignored.append(alt)
            continue
        if "numeric keypad" in low:
            saw_keypad = True
            ignored.append(alt)
            continue
        if "commands keyboard focus" in low:
            saw_focus = True
            ignored.append(alt)
            continue
        if re.search(r"\bfn\b|laptop", low):    # fn+... on a laptop keyboard: the full-size key is the other alternative
            ignored.append(alt)
            continue
        if NOT_A_KEY.search(alt):
            saw_mouse = True
            ignored.append(alt)
            continue
        base = re.sub(r"\s*\([^)]*\)", "", alt).strip()    # drop "(on computer keyboard)" and other conditions
        if re.fullmatch(r"[A-Za-z0-9]+(\+[A-Za-z0-9]+)+", base) and not any(t in MODS for t in base.split("+")):
            saw_together = True              # F1+F4: two keys held together, not a chord we can send
            ignored.append(alt)
            continue
        got = None
        for variant in expand_pairs(base):
            c = parse_combo(variant)
            if c is None:
                got = None
                break
            got = (got or []) + [c]
        if got is None:
            unknown.append(alt)
        else:
            chords.extend(c for c in got if c not in chords)
    if chords and (unknown or saw_then):
        return "other", [], star, ignored + unknown
    if chords:
        return "keys", chords, star, ignored
    if saw_mouse or saw_then:
        return "mouse", [], star, ignored
    if unknown:
        return "other", [], star, ignored + unknown
    if saw_keypad:
        return "keypad", [], star, ignored
    if saw_focus:
        return "focus", [], star, ignored
    return "other", [], star, ignored


# One shortcut that Avid gives in a paragraph and not in a table (printed page 8, "Pro Tools Search").
EXTRA_ROWS = [
    {"page": 14, "section": "Pro Tools Search", "action": "Open the Pro Tools Search field",
     "mac": "Control+Shift+S", "windows": "Start+Shift+S"},
]


# Table rows that are notes, not shortcuts. Each starts with the text in this list and is dropped.
NOTES = ("* The Automation Follows Edit", "Additional Options menu commands are")


def build(columns, heads):
    rows = [r for r in table_reader.rows(columns, heads) if not r["action"].startswith(NOTES)] + EXTRA_ROWS
    out, seen = [], {}
    for r in rows:
        section = re.sub(r"^\d+ ", "", r["section"])
        function = r["action"]
        kind, chords, star, ignored = clean_keys(r["mac"])
        if "Numeric Keypad" in section and kind == "keys":
            # These tables are for the numeric keypad: a plain 6 there is the keypad's 6.
            kind, chords, ignored = "keypad", [], ignored + [r["mac"]]
        key = f"{section}|{function}"
        seen[key] = seen.get(key, 0) + 1
        if seen[key] > 1:
            key += f" ({seen[key]})"
        row = {"key": key, "section": section, "function": function, "page": printed(r["page"]),
               "mac_text": r["mac"], "windows_text": r["windows"], "kind": kind, "chords": chords}
        if star:
            row["system_conflict"] = True
        if ignored:
            row["ignored"] = ignored
        out.append(row)
    return out


SELFTEST = [
    ("Spacebar", ("keys", ["space"])),
    ("Shift+Spacebar", ("keys", ["shift+space"])),
    ("Command+J, or Option+Spacebar", ("keys", ["cmd+j", "alt+space"])),
    ("Command+Shift+L, or Control-click on Transport Play button", ("keys", ["cmd+shift+l"])),
    ("Command-click on track Solo", ("mouse", [])),
    ("Command+Period (.)", ("keys", ["cmd+period"])),
    ("Command+Backslash (\\)", ("keys", ["cmd+backslash"])),
    ("Option+[", ("keys", ["alt+bracketleft"])),
    ("Command+Option+[ or ]", ("keys", ["cmd+alt+bracketleft", "cmd+alt+bracketright"])),
    ("Command+Spacebar, F12, or 3 (on numeric keypad)*", ("keys", ["cmd+space", "f12"])),
    ("Control+Option+Command+K", ("keys", ["cmd+ctrl+alt+k"])),
    ("Left/Right Arrow keys (when selection exceeds window view)", ("keys", ["left", "right"])),
    ("Command+Plus/Minus (+/\u2013) keys", ("keys", ["cmd+plus", "cmd+minus"])),
    ("Option+Control+, (comma)", ("keys", ["ctrl+alt+comma"])),
    ("Command+Option+Shift+Forward Slash (/)", ("keys", ["cmd+alt+shift+slash"])),
    ("Command+1 (on numeric keypad)", ("keypad", [])),
    ("F1, or Option+1 (on computer keyboard)", ("keys", ["f1", "alt+1"])),
    ("Shfit+F4", ("keys", ["shift+f4"])),
    ("Control+Option+Command+Up arrow or Down arrow", ("keys", ["cmd+ctrl+alt+up", "cmd+ctrl+alt+down"])),
    ("Return, then press Command+A", ("other", [])),
    ("Click to select first item, then Shift-click another item", ("mouse", [])),
    ("F6+F7, F7+F8, or Command+7 (on computer keyboard)", ("keys", ["cmd+7"])),
    ("Shift+Up Arrow/Shift+Down Arrow", ("keys", ["shift+up", "shift+down"])),
    ("Shift+Home (full-sized keyboard) fn+Shift+Left Arrow (laptop)", ("keys", ["shift+home"])),
    ("Option+Minus (\u2013) key (on computer keyboard)", ("keys", ["alt+minus"])),
    ("Command+K\u2018", ("keys", ["cmd+k"])),
    ("Command+Shift+\u0027 and more", ("other", [])),
]


def selftest():
    bad = 0
    for text, (kind, chords) in SELFTEST:
        got = clean_keys(text)
        if (got[0], got[1]) != (kind, chords):
            bad += 1
            print(f"FAIL {text!r}: got {got[:2]}, want {(kind, chords)}")
    # The star marks a key that macOS also uses.
    assert clean_keys("Command+Option+Spacebar*")[2] is True
    assert clean_keys("Spacebar")[2] is False
    if bad:
        sys.exit(1)
    print(f"ok: {len(SELFTEST)} examples")


def main(argv):
    if argv[1:] == ["--selftest"]:
        selftest()
        return
    cols_path, heads_path, out_path = argv[1:4]
    columns = table_reader.read(cols_path)
    heads = table_reader.headings(table_reader.read(heads_path))
    rows = build(columns, heads)
    doc = {"source": "Avid, Pro Tools Shortcuts Guide, version 2025.6 (created 2025-05-20, REV A), "
                     "https://resources.avid.com/SupportFiles/PT/Pro_Tools_Shortcuts_2025.6.pdf",
           "taken": "2026-12-22", "rows": rows}
    with open(out_path, "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
        f.write("\n")
    kinds = {}
    for r in rows:
        kinds[r["kind"]] = kinds.get(r["kind"], 0) + 1
    print(len(rows), "rows", kinds)


if __name__ == "__main__":
    main(sys.argv)
