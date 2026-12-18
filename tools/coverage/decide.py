"""Record decisions in data/coverage/<daw>.json.

Usage: python3 -I tools/coverage/decide.py reaper|live < lines.txt
Each line:   <source key> => <action id> [also=a,b] [use=N] [cmd=N] [ctx=view] [label=Text_with_underscores] [alias] [doubt=text...]
             (alias = same function as another row in a different view; its key is not the binding)
       or:   <source key> => x <reason>
For Reaper the source key is the command id. For Live it is "<section>|<function>".
Re-recording a key replaces its earlier decision.
"""
import json
import re
import sys

ROOT = __file__.rsplit("/tools/", 1)[0]


def parse_line(line):
    key, _, rest = line.partition(" => ")
    key, rest = key.strip(), rest.strip()
    if rest.startswith("x ") or rest == "x":
        return key, {"excluded": rest[2:].strip()}
    parts = rest.split(" ")
    d = {"action": parts[0]}
    doubt = []
    for p in parts[1:]:
        if p.startswith("also="):
            d["also"] = p[5:].split(",")
        elif p.startswith("use="):
            d["use"] = int(p[4:])
        elif p.startswith("cmd="):
            d["reaper_command"] = int(p[4:])
        elif p.startswith("ctx="):
            d["context"] = p[4:]
        elif p.startswith("label="):
            d["label"] = p[6:].replace("_", " ")
        elif p == "alias":
            d["alias"] = True
        elif p.startswith("doubt="):
            doubt.append(p[6:])
        elif doubt:
            doubt.append(p)
        else:
            raise SystemExit(f"bad token {p!r} in: {line}")
    if doubt:
        d["doubt"] = " ".join(doubt)
    return key, d


def resolve(daw, key, keys):
    """Live keys may be given as a unique prefix of the real key."""
    if daw != "live" or key in keys:
        return key
    hits = [k for k in keys if k.startswith(key)]
    if len(hits) != 1:
        raise SystemExit(f"cannot resolve row {key!r}: {len(hits)} candidates {hits[:3]}")
    return hits[0]


def main(daw):
    path = f"{ROOT}/data/coverage/{daw}.json"
    doc = json.load(open(path, encoding="utf8"))
    keys = [r["key"] for r in json.load(open(f"{ROOT}/data/sources/live-12-mac.json"))["rows"]] if daw == "live" else []
    n = 0
    for line in sys.stdin.read().splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        key, d = parse_line(line)
        key = resolve(daw, key, keys)
        doc["decisions"][key] = d
        n += 1
    doc["decisions"] = dict(sorted(doc["decisions"].items(), key=lambda kv: (len(kv[0]) if daw == "reaper" else 0, kv[0])))
    json.dump(doc, open(path, "w", encoding="utf8"), indent=1, ensure_ascii=False)
    open(path, "a").write("\n")
    print(f"{n} decisions recorded; {len(doc['decisions'])} total in {daw}.json")


if __name__ == "__main__":
    main(sys.argv[1])
