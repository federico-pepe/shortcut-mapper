"""Turn the "Default Key Commands" pages of Cubase's Operation Manual into data/sources/cubase-16-mac.json.

Usage: python3 -I make_source.py LINES.tsv OUT.json      (LINES.tsv comes from pdf_lines.swift; it is only parsed)
       python3 -I make_source.py --selftest

A row keeps the manual's key text and, when it is a key press, the cleaned chords (a keypad key is `num1`, `nummultiply` and so on). The manual
writes both systems in one text: "Ctrl/Cmd" is Command on a Mac and "Alt/Opt" is Option.
"""
import collections
import json
import re
import sys

MODS = {"Ctrl/Cmd": "cmd", "Alt/Opt": "alt", "Shift": "shift", "Ctrl": "ctrl"}
KEYS = {"Space": "space", "Tab": "tab", "Return": "enter", "Home": "home", "End": "end", "Page Up": "pageup",
        "Page Down": "pagedown", "Up Arrow": "up", "Down Arrow": "down", "Left Arrow": "left", "Right Arrow": "right",
        "Backspace": "backspace", "Delete": "delete", ".": "period", ",": "comma"}

# Return is the main key and Enter the one on the keypad. The decimal key types another character per layout.
KEYPAD = {"Enter": "numenter", "Num *": "nummultiply", "Num /": "numdivide", "Num +": "numplus", "Num -": "numminus",
          "Num .": "numdecimal", "Num ,": "numdecimal", "Num ;": "numdecimal", **{f"Num {n}": f"num{n}" for n in range(10)}}
ROW_GAP = 22  # points: lines of one cell are at most 20 apart, rows at least 26


def parse_one(text):
    """The chord of one key press, or None for a text that is not one."""
    mods, rest = [], text.strip()
    while m := re.match(r"(Ctrl/Cmd|Alt/Opt|Shift|Ctrl)-\s*(?=\S)", rest):
        mods.append(MODS[m.group(1)])
        rest = rest[m.end():]
    key = KEYS.get(rest) or KEYPAD.get(rest) or (rest.lower() if re.fullmatch(r"[A-Z0-9]|F\d{1,2}", rest) else None)
    return "+".join(mods + [key]) if key else None


def parse_key_text(text):
    """(kind, chords) of a cell, which can hold alternatives with "or". Main keys go before keypad keys, because
    every keyboard has them."""
    chords = [parse_one(p) for p in text.split(" or ")]
    if None in chords:
        return "other", []
    chords = list(dict.fromkeys(chords))
    return "keys", sorted(chords, key=lambda c: c.split("+")[-1] in KEYPAD.values())


def expand(function, text):
    """A row for a range ("Set Marker 3 to 9", "Ctrl/Cmd- 3 to 9") becomes one row per number."""
    if m := re.fullmatch(r"(.+ )1-9", function):  # "Workspace 1-9", "Alt/Opt- Num 1- Num 9"
        text = text.replace("Num 1- Num 9", "Num 1 to Num 9")
        function = f"{m.group(1)}1 to 9"
    f = re.search(r"\b(\d) to (\d)$", function)
    if not f:
        return [(function, text)]
    first, last = int(f.group(1)), int(f.group(2))
    ends = {tuple(map(int, m)) for m in re.findall(r"(\d) to (?:Num )?(\d)", text)}
    if ends != {(first, last)}:
        raise SystemExit(f"range of {function!r} does not match {text!r}")
    return [(function[:f.start()] + str(n), re.sub(r"\d to (?:Num )?\d", str(n), text)) for n in range(first, last + 1)]


def join_pieces(cells):
    """PDFKit can cut one line in pieces ("Alt/Opt-" and "."): join those with the same top. {top: text}."""
    out = {}
    for top, _, text in sorted(cells):
        near = next((t for t in out if abs(t - top) < 1), top)
        out[near] = f"{out[near]} {text}" if near in out else text
    return out


def read_tables(lines):
    """[category, function, more function lines, key text] for each table row, in the order of the manual."""
    pages = collections.defaultdict(lambda: ([], []))
    for line in lines:
        page, col, x, top, text = line.rstrip("\n").split("\t")
        if 60 < float(top) < 780:  # the running title and the page number are outside
            pages[int(page)][int(col)].append((float(top), float(x), text))
    category, rows = None, []
    for page in sorted(pages):
        left, keys = sorted(pages[page][0]), join_pieces(pages[page][1])
        begin, end, last = (0 if category else 780), 780, 0
        for top, x, text in left:
            if x < 70:  # a heading
                m = re.fullmatch(r"(.+) Category", text)
                if m:
                    category, begin = m.group(1), min(begin, top)
                elif category:
                    end = top  # the next section of the manual
                    break
            elif category and text != "Option":
                hit = next((t for t in keys if abs(t - top) < 3), None)
                if hit is not None:
                    rows.append([category, text, [], keys.pop(hit)])
                elif top - last < ROW_GAP:
                    rows[-1][2].append(text)
                elif text.endswith("."):  # PDFKit glues a lone "." from the key column to the function
                    rows.append([category, text[:-1], [], "."])
                else:
                    raise SystemExit(f"page {page}: no key text for {text!r}")
            last = top
        lost = [k for t, k in keys.items() if begin < t < end and k != "Key command"]
        if lost:
            raise SystemExit(f"page {page}: key texts without a function: {lost}")
        if end < 780:
            break
    return rows


def build(lines):
    out, seen = [], set()
    for category, function, more, text in read_tables(lines):
        detail = " ".join(more)
        if function.endswith(":"):
            function = function[:-1]  # "Down:" with an explanation on the next lines
        elif detail:
            function, detail = f"{function} {detail}", ""
        for name, key_text in expand(function, text):
            key = f"{category}|{name}"
            if key in seen:
                raise SystemExit(f"two rows named {key}")
            seen.add(key)
            kind, chords = parse_key_text(key_text)
            row = {"key": key, "page": category, "function": name, "mac_text": key_text, "kind": kind, "chords": chords}
            if detail:
                row["detail"] = detail
            out.append(row)
    return out


def selftest():
    cases = {
        "T": ("keys", ["t"]), "Shift- Q": ("keys", ["shift+q"]), "Ctrl/Cmd- Shift- Down Arrow": ("keys", ["cmd+shift+down"]),
        "Delete or Backspace": ("keys", ["delete", "backspace"]), "F12": ("keys", ["f12"]), "Alt/Opt- .": ("keys", ["alt+period"]),
        "Ctrl/Cmd- Alt/Opt- Up Arrow or Page Up": ("keys", ["cmd+alt+up", "pageup"]), "Return": ("keys", ["enter"]),
        "Enter": ("keys", ["numenter"]), "Num . or Num , or Num ;": ("keys", ["numdecimal"]), "Shift- Num -- *": ("other", []),
        "Ctrl/Cmd- Num -": ("keys", ["cmd+numminus"]), "Num 3 or Shift- 3": ("keys", ["shift+3", "num3"]), "Insert": ("other", []),
    }
    for text, want in cases.items():
        assert parse_key_text(text) == want, (text, parse_key_text(text))
    assert expand("Set Marker 3 to 9", "Ctrl/Cmd- Num 3 to Num 9 or Ctrl/Cmd- 3 to 9")[6] == ("Set Marker 9", "Ctrl/Cmd- Num 9 or Ctrl/Cmd- 9")
    assert expand("Workspace 1-9", "Alt/Opt- Num 1- Num 9")[1] == ("Workspace 2", "Alt/Opt- Num 2")
    assert expand("Undo", "Ctrl/Cmd- Z") == [("Undo", "Ctrl/Cmd- Z")]
    assert join_pieces([(632.3, 357.0, "."), (632.0, 318.0, "Alt/Opt-")]) == {632.0: "Alt/Opt- ."}
    table = ["1\t0\t57\t70\tTransport Category", "1\t0\t91\t111\tOption", "1\t1\t316\t111\tKey command",
             "1\t0\t91\t138\tDown:", "1\t1\t318\t138\tDown Arrow", "1\t0\t91\t157\tSelect next", "1\t0\t91\t184\tExchange Time Formats."]
    assert read_tables(table) == [["Transport", "Down:", ["Select next"], "Down Arrow"], ["Transport", "Exchange Time Formats", [], "."]]
    print(f"selftest ok ({len(cases) + 5} cases)")


if __name__ == "__main__":
    if sys.argv[1:] == ["--selftest"]:
        selftest()
    elif len(sys.argv) == 3:
        with open(sys.argv[1], encoding="utf8") as f:
            rows = build(f)
        with open(sys.argv[2], "w", encoding="utf8") as f:
            json.dump({"source": "Steinberg, Cubase Pro 16 Operation Manual (16.0.0, 2026-11-04), Default Key Commands, pages 1510 to 1523 (steinberg.help)",
                       "rows": rows}, f, indent=1, ensure_ascii=False)
            f.write("\n")
        print(f"{len(rows)} rows: {dict(collections.Counter(r['kind'] for r in rows))}")
        for r in rows:
            if r["kind"] == "other":
                print(f"OTHER {r['key']}: {r['mac_text']!r}")
    else:
        raise SystemExit(__doc__)
