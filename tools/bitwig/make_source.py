"""Make data/sources/bitwig-5-mac.json from the Bitwig Studio User Guide and Bitwig's release notes.

Usage: python3 -I make_source.py PAGES.tsv NOTES_DIR OUT.json
       python3 -I make_source.py --selftest

The guide has no table of keys: they are in the text. So a person read it and wrote ROWS below, and this script makes sure
that every row's quote is on the page that it names. The Mac key is read from the quote, not typed twice.
PAGES.tsv comes from `swift tools/pdf/pages.swift GUIDE.pdf`. NOTES_DIR holds 2.3.html, 2.4.html ... from
https://downloads.bitwig.com/<version>/Release-Notes-<version>.html. The files are only read, never run.
"""
import html
import json
import re
import sys

# page (a PDF page number, or "notes <version>") | function | quote with the Mac key, the last key of the quote counts
ROWS = """
64|Inspector Panel|toggle its visibility by pressing [I]
64|Detail Editor Panel|toggle its visibility by pressing [E]
64|Automation Editor Panel|toggle its visibility by pressing [A]
64|Device Panel|toggle its visibility by pressing [D]
64|Mixer Panel|toggle its visibility by pressing [M]
64|Browser Panel|toggle its visibility by pressing [ALT]+[B]
80|Zoom in|([CMD]+[PLUS]
80|Zoom out|([CMD]+[MINUS]
81|Toggle adaptive beat grid|or press [SLASH]
82|Lower the grid resolution|by pressing [COMMA]
82|Raise the grid resolution|to lower the grid resolution or [PERIOD]
82|Previous grid subdivision|by pressing [ALT]+[COMMA]
82|Next grid subdivision|to lower the grid resolution or [ALT]+[PERIOD]
84|Pointer tool|switch to this tool by pressing [1]
85|Time Selection tool|switch to this tool by pressing [2]
85|Pen tool|switch to this tool by pressing [3]
85|Eraser tool|switch to this tool by pressing [4]
85|Knife tool|switch to this tool by pressing [5]
88|Extend track selection up|hold [SHIFT] while cycling thru tracks with [UP ARROW]
88|Extend track selection down|hold [SHIFT] while cycling thru tracks with [UP ARROW] or [DOWN ARROW]
89|Group tracks|([CMD]+[G]
89|Ungroup tracks|([CMD]+[SHIFT]+[G]
89|Copy|([CMD]+[C]
89|Cut|([CMD]+[X]
89|Paste|([CMD]+[V]
89|Duplicate|([CMD]+[D]
89|Delete|press [DELETE] or [BACKSPACE]
92|Activate/Deactivate Track|press [ALT]+[A]
97|Toggle the All Sources page|([CMD]+[0]
145|Consolidate|([CMD]+[J]
154|Switch between Object and Time Selection|Or press [CTRL]+[T]
155|Move clips left by the grid|press [ALT]+[LEFT ARROW]
155|Move clips right by the grid|press [ALT]+[LEFT ARROW] or [ALT]+[RIGHT ARROW]
155|Move clips left by a fine amount|press [SHIFT]+[ALT]+[LEFT ARROW]
155|Move clips right by a fine amount|press [SHIFT]+[ALT]+[LEFT ARROW] or [SHIFT]+[ALT]+[RIGHT ARROW]
156|Split|Split ([CTRL]+[E] [[CMD]+[E]
156|Set Object Start|Set Object Start ([SHIFT]+[8]
156|Set Object End|Set Object End ([SHIFT]+[9]
156|Fade In to Here|Fade In to Here ([SHIFT]+[7]
156|Fade Out from Here|Fade Out from Here ([SHIFT]+[0]
157|First track|([CMD]+[UP ARROW]
157|Last track|([CMD]+[UP ARROW] or [CMD]+[DOWN ARROW]
169|Play or stop|pressing either [SPACE BAR]
170|Play from the beginning|press [ALT]+[SPACE BAR]
170|Play from the Global Playhead|press [SHIFT]+[SPACE BAR]
298|Select All|([CMD]+[A]
353|Notes: select previous|previous or next note event: press [ALT]+[LEFT ARROW]
353|Notes: select next|previous or next note event: press [ALT]+[LEFT ARROW] or [ALT]+[RIGHT ARROW]
354|Notes: transpose up an octave|selected note events by an octave (±12 semitones) : press [SHIFT]+[UP ARROW]
354|Notes: transpose down an octave|selected note events by an octave (±12 semitones) : press [SHIFT]+[UP ARROW] or [SHIFT]+[DOWN ARROW]
354|Notes: gain up 6 dB|gain for the selected note events by ±6 dB: press [ALT]+[UP ARROW]
354|Notes: gain down 6 dB|gain for the selected note events by ±6 dB: press [ALT]+[UP ARROW] or [ALT]+[DOWN ARROW]
354|Notes: gain up 1 dB|gain for the selected note events by ±1 dB: press [SHIFT]+[ALT]+[UP ARROW]
354|Notes: gain down 1 dB|gain for the selected note events by ±1 dB: press [SHIFT]+[ALT]+[UP ARROW] or [SHIFT]+[ALT]+[DOWN ARROW]
466|Toggle Snap|Toggle Snap command (default mapping: [S]
notes 2.3|Set loop region to selected region|(Ctrl/Cmd + L
notes 2.4|Unselect all|Edit menu, with escape
notes 5.2|Zoom track lanes in|([SHIFT]+[CMD]+[+]
notes 5.2|Zoom track lanes out|([SHIFT]+[CMD]+[-]
notes 6.0|Toggle Track Solo / Cue|Toggle Track Solo / Cue [SHIFT]-[S]
notes 6.0|Toggle Track Mute|Toggle Track Mute [SHIFT]-[M]
notes 6.0|Clear VU Meter Peaks & Clipping|Clear VU Meter Peaks & Clipping [ALT]-[C]
notes 6.0|Toggle Arranger Loop|function is now [SHIFT]-[L]
notes 6.0|View follows playhead|View follows playhead [⇧]-[F]
notes 6.0|Show or hide all automation of the track|For any track selected, [SHIFT]-[A]
"""
NAMES = {"SPACE BAR": "space", "UP ARROW": "up", "DOWN ARROW": "down", "LEFT ARROW": "left", "RIGHT ARROW": "right",
         "DELETE": "delete", "BACKSPACE": "backspace", "+": "plus", "-": "minus", "PLUS": "plus", "MINUS": "minus",
         "SLASH": "slash", "COMMA": "comma", "PERIOD": "period", "⇧": "shift", "CMD": "cmd", "CTRL": "ctrl", "ALT": "alt",
         "SHIFT": "shift", "escape": "escape"}
ORDER = ["cmd", "ctrl", "alt", "shift"]


def chord(quote):
    """The last key of the quote as a chord."""
    if quote.endswith("Ctrl/Cmd + L"):
        return "cmd+l"
    if quote.endswith("escape"):
        return "escape"
    if quote.startswith("hold [SHIFT] while"):   # the text names the modifier earlier in the sentence
        return "shift+" + NAMES[re.findall(r"\[([^\[\]]+)\]", quote)[-1]]
    keys = re.search(r"((?:\[[^\[\]]+\][+-])*\[[^\[\]]+\])$", quote)
    if not keys:
        raise SystemExit(f"no key at the end of: {quote}")
    names = [NAMES.get(k) or k.lower() for k in re.findall(r"\[([^\[\]]+)\]", keys[1])]
    if any(m not in ORDER for m in names[:-1]) or names[-1] in ORDER:
        raise SystemExit(f"cannot read the key in: {quote}")
    return "+".join([m for m in ORDER if m in names[:-1]] + [names[-1]])


def squeeze(text):
    return re.sub(r"\s+", "", text)


def build(text_of):
    """The source rows. text_of(page) gives the text of a page. A quote that is not there stops the script."""
    rows = []
    for line in ROWS.strip().splitlines():
        page, function, quote = line.split("|")
        if squeeze(quote) not in squeeze(text_of(page)):
            raise SystemExit(f"page {page} does not say: {quote}")
        chords = ["backspace", "delete"] if function == "Delete" else [chord(quote)]
        where = f"Release Notes {page[6:]}" if page.startswith("notes") else f"User Guide p. {page}"
        rows.append({"key": f"{where}|{function}", "page": where, "function": function, "mac_text": quote, "kind": "keys", "chords": chords})
    return rows


def selftest():
    cases = {"press [ALT]+[LEFT ARROW] or [ALT]+[RIGHT ARROW]": "alt+right", "([CMD]+[SHIFT]+[G]": "cmd+shift+g", "([SHIFT]+[CMD]+[-]": "cmd+shift+minus",
             "playhead [⇧]-[F]": "shift+f", "[SPACE BAR]": "space", "Split ([CTRL]+[E] [[CMD]+[E]": "cmd+e", "(Ctrl/Cmd + L": "cmd+l",
             "hold [SHIFT] while cycling thru tracks with [UP ARROW] or [DOWN ARROW]": "shift+down"}
    for quote, want in cases.items():
        assert chord(quote) == want, (quote, chord(quote))
    everything = ROWS.replace("\n", " ")
    rows = build(lambda page: everything)
    assert len({r["key"] for r in rows}) == len(rows)
    try:
        build(lambda page: "")
    except SystemExit:
        print(f"selftest ok ({len(cases) + 2} cases)")
    else:
        raise SystemExit("a missing quote was not noticed")


if __name__ == "__main__":
    if sys.argv[1:] == ["--selftest"]:
        selftest()
    elif len(sys.argv) == 4:
        with open(sys.argv[1], encoding="utf8") as f:
            pages = dict(line.rstrip("\n").split("\t", 1) for line in f)

        def text_of(page):
            if not page.startswith("notes "):
                return pages[page]
            with open(f"{sys.argv[2]}/{page[6:]}.html", encoding="utf8", errors="replace") as f:
                return html.unescape(re.sub(r"<[^>]+>", " ", f.read()))

        rows = build(text_of)
        with open(sys.argv[3], "w", encoding="utf8") as f:
            json.dump({"source": "Bitwig Studio User Guide 5.3 and Bitwig's release notes (bitwig.com), default key commands, Mac", "rows": rows},
                      f, indent=1, ensure_ascii=False)
            f.write("\n")
        print(f"{len(rows)} rows, every quote found")
    else:
        raise SystemExit(__doc__)
