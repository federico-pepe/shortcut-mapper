"""Record decisions in data/coverage/<daw>.json.

Usage: python3 -I tools/coverage/decide.py reaper|live|logic|<id from data/coverage/daws.json> < lines.txt
Each line:   <source key> => <action id> [also=a,b] [use=N] [cmd=N] [ctx=view] [label=Text_with_underscores] [alias] [doubt=text...]
             (alias = same function as another row in a different view; its key is not the binding)
       or:   <source key> => x <reason>
For Reaper the source key is the command id. For Live it is "<section>|<function>"; for Logic "<page>|<function>";
for Pro Tools "<section>|<function>" (a repeated one ends in " (2)").
cmd=N names the Reaper command for the export table. On a Reaper row it replaces the row's own command there:
clip.consolidate has the key of 42432 (needs a time selection), but the export binds 41588 (works without one).
Put doubt=... LAST: it takes the rest of the line.
Re-recording a key replaces its earlier decision.
"""
import json
import re
import sys

ROOT = __file__.rsplit("/tools/", 1)[0]


def parse_line(line):
    if " => " not in line:
        raise SystemExit(f"missing ' => ' in: {line}")
    key, _, rest = line.partition(" => ")
    key, rest = key.strip(), rest.strip()
    if rest.startswith("x ") or rest == "x":
        return key, {"excluded": rest[2:].strip()}
    parts = rest.split(" ")
    if not re.fullmatch(r"[a-z]+(\.[a-z_]+)+", parts[0]):
        raise SystemExit(f"bad action id {parts[0]!r} in: {line}")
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
    if daw == "reaper" or key in keys:
        return key
    hits = [k for k in keys if k.startswith(key)]
    if len(hits) != 1:
        raise SystemExit(f"cannot resolve row {key!r}: {len(hits)} candidates {hits[:3]}")
    return hits[0]


def main(daw):
    registry = {d["id"]: d for d in json.load(open(f"{ROOT}/data/coverage/daws.json", encoding="utf8"))["daws"]}
    if daw in registry:
        path = f"{ROOT}/{registry[daw]['decisions']}"
        source = f"{ROOT}/{registry[daw]['source']}"
    else:
        path = f"{ROOT}/data/coverage/{daw}.json"
        src = {"live": "live-12-mac", "logic": "logic-pro-mac"}.get(daw)
        source = f"{ROOT}/data/sources/{src}.json" if src else None
    doc = json.load(open(path, encoding="utf8"))
    keys = [r["key"] for r in json.load(open(source, encoding="utf8"))["rows"]] if source else []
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
