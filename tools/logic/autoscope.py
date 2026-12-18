"""Usage: python3 -I tools/coverage/sync.py --final | python3 -I tools/logic/autoscope.py

Read sync.py's CONFLICT lines from stdin; for each, scope the action whose source row is on the
later page (the legacy 28 and earlier pages keep the global key). Patches data/coverage/logic.json."""
import json,re,sys
R=__file__.rsplit("/tools/", 1)[0] + "/"
rows=json.load(open(R+"data/sources/logic-pro-mac.json"))["rows"]
order={r["key"]:i for i,r in enumerate(rows)}
page={r["key"]:r["page"] for r in rows}
D=json.load(open(R+"data/coverage/logic.json")); d=D["decisions"]
owner={}
for k,v in d.items():
    if v.get("action") and not v.get("alias"):
        owner.setdefault(v["action"],k)
        for a in v.get("also",[]): owner.setdefault(a,k)
legacy={"transport.play_stop","transport.record","transport.loop_toggle","transport.rewind","transport.metronome_toggle","track.new_audio","track.new_midi","track.delete","track.duplicate","track.mute","track.solo","track.arm","clip.split","clip.consolidate","clip.quantize","edit.undo","edit.redo","edit.cut","edit.copy","edit.paste","edit.select_all","file.save","file.new","file.open","view.zoom_in","view.zoom_out","view.toggle_browser","view.toggle_mixer"}
def slug(p): return re.sub(r"[^a-z]+","_",p.lower()).strip("_")
n=0
for line in sys.stdin:
    m=re.match(r"CONFLICT logic (\S+) \[global\]: (.*)",line)
    if not m: continue
    acts=[a.strip() for a in m.group(2).split(",")]
    acts.sort(key=lambda a:(a not in legacy, order[owner[a]]))
    for a in acts[1:]:
        k=owner[a]; d[k]["context"]=slug(page[k]); n+=1
        print(f"scope {a} ({m.group(1)}) -> {d[k]['context']}; keeps global: {acts[0]}")
json.dump(D,open(R+"data/coverage/logic.json","w"),indent=1,ensure_ascii=False); open(R+"data/coverage/logic.json","a").write("\n")
print(n,"scoped")
