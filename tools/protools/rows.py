"""Group the column lines printed by pdf_lines.swift into table rows.

Usage: python3 -I tools/protools/rows.py COLUMNS.tsv HEADINGS.tsv      (prints one row per line, for a trial)

COLUMNS.tsv: pdf_lines.swift output with three columns (Action, Mac, Windows).
HEADINGS.tsv: the same pages read as one wide column. Lines taller than 15 points are section headings.
"""
import sys

BODY_MAX_HEIGHT = 11.0   # table text is 9.5 points tall, headings and titles are taller
ROW_GAP = 15.0           # lines of one cell are about 12.8 points apart, rows are 18 or more


def read(path):
    out = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            p = line.rstrip("\n").split("\t")
            out.append({"page": int(p[0]), "col": int(p[1]), "x": float(p[2]), "top": float(p[3]),
                        "h": float(p[4]), "text": p[5]})
    return out


def join(parts):
    """Join the lines of one cell. A line that ends in - / or + continues the word on the next line."""
    out = ""
    for p in parts:
        out += p if not out or out[-1] in "-/+" else " " + p
    return out


def headings(lines):
    return sorted(((l["page"], l["top"], l["text"]) for l in lines if l["h"] > 15.0))


def rows(columns, heads):
    """Yield {"page","section","action","mac","windows"} for each table row, in page order."""
    body = [l for l in columns if l["h"] < BODY_MAX_HEIGHT]
    # Text above a table's header line (intro paragraphs) is not a row.
    header_top = {}
    for l in body:
        if l["col"] == 0 and l["text"] == "Action":
            header_top[l["page"]] = l["top"]
    body = [l for l in body if l["top"] >= header_top.get(l["page"], 0)]
    body.sort(key=lambda l: (l["page"], l["top"], l["col"]))
    section = ""
    groups, cur, last = [], [], None
    for l in body:
        if last is None or l["page"] != last["page"] or l["top"] - last["top"] > ROW_GAP:
            if cur:
                groups.append(cur)
            cur = []
        cur.append(l)
        last = l
    if cur:
        groups.append(cur)
    for g in groups:
        page, top = g[0]["page"], g[0]["top"]
        for hp, ht, htext in heads:
            if (hp, ht) <= (page, top):
                section = htext
        cells = {0: [], 1: [], 2: []}
        for l in g:
            cells[l["col"]].append(l["text"])
        action, mac, win = (join(cells[k]) for k in (0, 1, 2))
        if (action, mac, win) == ("Action", "Mac", "Windows") or not action or action.isdigit():
            continue
        yield {"page": page, "section": section, "action": action, "mac": mac, "windows": win}


if __name__ == "__main__":
    cols, heads = read(sys.argv[1]), headings(read(sys.argv[2]))
    for r in rows(cols, heads):
        print(f'{r["page"]}|{r["section"]}|{r["action"]} => {r["mac"]} || {r["windows"]}')
