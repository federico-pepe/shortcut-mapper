"""Turn the TSV written by dump_actions.lua into data/sources/reaper-7-86-main.json.

Usage: python3 -I make_source.py ACTIONS_TSV OUT_JSON
"""
import json
import sys


def main(tsv, out):
    rows, version = [], None
    for line in open(tsv, encoding="utf8"):
        parts = line.rstrip("\n").split("\t")
        if parts[0] == "# version":
            version = parts[1]
            continue
        if not parts[0].isdigit():
            continue
        shortcuts = [s for s in (parts[2].split(" | ") if len(parts) > 2 and parts[2] else [])]
        rows.append({"id": int(parts[0]), "name": parts[1], "shortcuts": shortcuts})
    doc = {
        "source": "REAPER action list, Main section, read from the installed app with tools/reaper/dump_actions.lua",
        "taken": "2026-12-18",
        "app_version": version,
        "rows": rows,
    }
    json.dump(doc, open(out, "w", encoding="utf8"), indent=1, ensure_ascii=False)
    open(out, "a").write("\n")
    print(f"{len(rows)} rows, version {version}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
