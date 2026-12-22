"""Group the column lines printed by pdf_lines.swift into table rows.

Usage: python3 -I tools/protools/rows.py COLUMNS.tsv HEADINGS.tsv      (prints one row per line, for a trial)

COLUMNS.tsv: pdf_lines.swift output (page, table, column, x, top, height, text).
HEADINGS.tsv: pdf_lines.swift output with WIDE (the page as one column). Lines taller than 15 points are
section headings.
"""
import sys

CELL_MIN_HEIGHT, CELL_MAX_HEIGHT = 9.0, 9.8   # table text is 9.5 points tall, notes and paragraphs are taller
NOTE_HEIGHT = 10.6                            # the tallest cell text in the Action column
ACTION_X = 75.8                               # where the text of the Action column starts
ROW_GAP = 15.0                                # lines of one cell are about 12.8 points apart, rows are 18 or more


def read(path):
    out = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            p = line.rstrip("\n").split("\t")
            out.append({"page": int(p[0]), "table": float(p[1]), "col": int(p[2]), "x": float(p[3]),
                        "top": float(p[4]), "h": float(p[5]), "text": p[6]})
    return out


def join(parts):
    """Join the lines of one cell. A line that ends in - / or + continues the word on the next line."""
    out = ""
    for p in parts:
        out += p if not out or out[-1] in "-/+" else " " + p
    return out


def headings(lines):
    return sorted(((l["page"], l["top"], l["text"]) for l in lines if l["h"] > 15.0))


def without_footnotes(lines):
    """Drop a footnote that sits under a table: a line that starts with * and the 10.5 point lines after it."""
    out, in_note, prev_top = [], False, None
    for l in sorted((l for l in lines if l["col"] == 0), key=lambda l: l["top"]):
        if l["text"].startswith("*") and l["h"] > CELL_MAX_HEIGHT:
            in_note = True
        elif in_note and not (l["h"] > CELL_MAX_HEIGHT and l["top"] - prev_top < ROW_GAP):
            in_note = False
        prev_top = l["top"]
        if in_note:
            out.append(l)
    return [l for l in lines if l not in out]


def table_rows(lines):
    """Rows of one table: [(top, {0: [text], 1: [text], 2: [text]})].

    A cell is 9.5 points tall. Some cells of the Action column are 10.5 points, so that column accepts them. The
    other columns do not, because there 10.5 points means a note or a page number."""
    def is_cell(l):
        top = CELL_MAX_HEIGHT if l["col"] else NOTE_HEIGHT
        return CELL_MIN_HEIGHT <= l["h"] <= top and l["top"] > l["table"] + 5 and (l["col"] or abs(l["x"] - ACTION_X) < 1.5)
    body = [l for l in without_footnotes(lines) if is_cell(l)]
    body.sort(key=lambda l: (l["top"], l["col"]))
    groups, last = [], None
    for l in body:
        if last is None or l["top"] - last > ROW_GAP:
            groups.append((l["top"], {0: [], 1: [], 2: []}))
        groups[-1][1][l["col"]].append(l["text"])
        last = l["top"]
    return groups


def rows(columns, heads):
    """Return [{"page","section","action","mac","windows"}] for each table row, in page order.

    A row that has an Action cell only is the rest of the row before: the Action cell went on after a gap
    (a paragraph break, or a page break). A row with Mac or Windows cells and no Action cell, at the top of a
    page, is the end of a row that ran over the page break."""
    tables = {}
    for l in columns:
        tables.setdefault((l["page"], l["table"]), []).append(l)
    out = []
    for (page, table) in sorted(tables):
        for top, cells in table_rows(tables[page, table]):
            section = ""
            for hp, ht, htext in heads:
                if (hp, ht) <= (page, top):
                    section = htext
            action, mac, win = (join(cells[k]) for k in (0, 1, 2))
            if action.isdigit():       # a page number
                continue
            if not mac and not win and out and out[-1]["page"] in (page, page - 1):
                out[-1]["action"] = join([out[-1]["action"], action])
                continue
            if not action:
                if out and out[-1]["page"] in (page, page - 1):
                    out[-1]["mac"] = join([out[-1]["mac"], mac]) if mac else out[-1]["mac"]
                    out[-1]["windows"] = join([out[-1]["windows"], win]) if win else out[-1]["windows"]
                continue
            out.append({"page": page, "section": section, "action": action, "mac": mac, "windows": win})
    return out


if __name__ == "__main__":
    cols, heads = read(sys.argv[1]), headings(read(sys.argv[2]))
    for r in rows(cols, heads):
        print(f'{r["page"]}|{r["section"]}|{r["action"]} => {r["mac"]} || {r["windows"]}')
