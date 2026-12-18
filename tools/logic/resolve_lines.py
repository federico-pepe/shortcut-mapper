"""Resolve Logic decision lines written by function name to full source keys, ready for decide.py.

Usage: python3 -I tools/logic/resolve_lines.py "Page A;Page B" < lines.txt | python3 -I tools/coverage/decide.py logic
Line:  <function, or a unique prefix of it> => <decide.py rest of line>
An exact function match wins; otherwise the prefix must match exactly one row on the listed pages.
"""
import json,sys
pages=sys.argv[1].split(";")
rows=[r for r in json.load(open(__file__.rsplit("/tools/", 1)[0] + "/data/sources/logic-pro-mac.json"))["rows"] if r["page"] in pages]
for line in sys.stdin.read().splitlines():
    if not line.strip(): continue
    fn,_,rest=line.partition(" => ")
    ex=[r for r in rows if r["function"]==fn]
    hits=ex if len(ex)==1 else [r for r in rows if r["function"].startswith(fn)]
    if len(hits)!=1: sys.exit(f"UNRESOLVED {fn!r}: {[h['key'] for h in hits][:4]}")
    print(f"{hits[0]['key']} => {rest}")
