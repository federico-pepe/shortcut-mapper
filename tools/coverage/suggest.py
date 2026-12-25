"""Suggest actions of two DAWs that may be the same function under two names, for a person to check.

Usage: python3 -I tools/coverage/suggest.py [--min 0.6] > suggestions.md
       python3 -I tools/coverage/suggest.py --draft <daw> [--min 0.6] > lines.txt
       python3 -I tools/coverage/suggest.py --score <daw>
       python3 -I tools/coverage/suggest.py --selftest
--draft is for a new DAW: it writes one decide.py line for each source row that looks like an action another
DAW already has. Check every line, delete the wrong ones, then feed the file to decide.py (it skips # lines).
--score drafts a DAW that is already decided and compares the draft with the decisions.
<daw> is live, logic or an id from data/coverage/daws.json.
It reads the vocabulary, the presets and the Reaper action list, and changes nothing. Names are compared as
word sets: words are brought to one form (WORDS), rare words count more than common ones, and two names with
opposite words (up and down, next and previous) are never a pair.
A pair is listed only when it would add something: one action has a key in DAW A and none in DAW B, the other
has a key in DAW B and none in DAW A.
"""
import collections
import itertools
import json
import math
import re
import sys

ROOT = __file__.rsplit("/tools/", 1)[0]
DAWS = ["ableton-live", "reaper", "logic-pro", "pro-tools", "cubase", "studio-pro", "fl-studio", "bitwig", "reason"]

# One form for words that DAWs use for the same thing. "" drops the word.
WORDS = {
    "region": "clip", "item": "clip", "event": "clip", "show": "open", "hide": "close", "view": "view",
    "display": "open", "enable": "enable", "disable": "disable", "activate": "enable", "deactivate": "disable",
    "on": "", "off": "", "switch": "toggle",
    "playhead": "cursor", "insertion": "cursor", "marker": "marker", "locator": "marker", "memory": "marker",
    "location": "marker", "metronome": "click", "cycle": "loop", "mixer": "mix", "erase": "delete", "remove": "delete",
    "clear": "delete", "create": "new", "add": "new", "insert": "new", "halve": "half", "forward": "next",
    "backward": "previous", "back": "previous", "rewind": "previous", "prior": "previous", "begin": "start",
    "beginning": "start", "increase": "up", "raise": "up", "decrease": "down", "lower": "down", "above": "up",
    "below": "down", "separate": "split", "cut": "cut", "glue": "join", "consolidate": "join", "merge": "join",
    "heal": "join", "duplicate": "duplicate", "repeat": "duplicate", "preference": "setting", "option": "setting",
    "windows": "window", "midi": "midi", "a": "", "an": "", "the": "", "of": "", "to": "", "in": "", "at": "", "and": "",
    "for": "", "by": "", "with": "", "from": "", "or": "", "current": "", "all": "all", "command": "", "selected": "select",
    "selection": "select", "session": "project", "song": "project", "set": "set", "zoomed": "zoom", "arm": "record_enable",
    "armed": "record_enable", "fullscreen": "full screen", "quantise": "quantize", "bars": "bar", "transients": "transient",
}
OPPOSITES = [frozenset(g) for g in [{"up", "down"}, {"next", "previous"}, {"start", "end"}, {"left", "right"}, {"zoom_in", "zoom_out"}, {"in", "out"},
             {"horizontal", "vertical"}, {"half", "double"}, {"copy", "paste", "cut", "delete", "duplicate"}, {"undo", "redo"},
             {"new", "delete"}, {"first", "last"}, {"split", "join"}, {"solo", "mute", "record"}, {"audio", "midi"},
             {"track", "clip", "note", "device", "scene"}, {"save", "open", "close", "import", "export"}, {"fade_in", "fade_out"}]]


def words(name):
    text = re.sub(r"\(.*?\)", " ", name.lower().replace("’", "'"))
    text = re.sub(r"\b(zoom|fade)[ -](in|out)\b", r"\1_\2 \1", text)
    text = re.sub(r"\b(show ?/ ?hide|hide ?/ ?show|open ?/ ?close|enable ?/ ?disable|show or hide|on ?/ ?off)\b", "toggle", text)
    out = set()
    for w in re.findall(r"[a-z_]+|\d+(?:/\d+)?", text):
        if w not in WORDS and len(w) > 2 and w.endswith("s") and not w.endswith(("ss", "us")):
            w = w[:-1]
        out.update(WORDS.get(w, w).split())
    return frozenset(out)


def opposite(a, b):
    """True when the names pull apart: each has a word of one group that the other does not have."""
    return any((a & g) and (b & g) and not (a & b & g) for g in OPPOSITES)


def score(a, b, weight):
    if not a & b or opposite(a, b):
        return 0.0
    shared = sum(weight(w) for w in a & b)
    return shared / sum(weight(w) for w in a | b)


def load(rel):
    with open(f"{ROOT}/{rel}", encoding="utf8") as f:
        return json.load(f)


def weigher(bags):
    """Rare words count more: `log(1 + names / names with the word)`, looked up from a table."""
    count = collections.Counter(w for b in bags for w in b)
    known = {w: math.log(1 + len(bags) / (1 + n)) for w, n in count.items()}
    rare = math.log(1 + len(bags))
    return lambda w: known.get(w, rare)


def source_and_decisions(daw):
    registry = {d["id"]: d for d in load("data/coverage/daws.json")["daws"]}
    if daw in registry:
        source, decisions = registry[daw]["source"], registry[daw]["decisions"]
    else:
        source, decisions = {"live": "data/sources/live-12-mac.json", "logic": "data/sources/logic-pro-mac.json"}[daw], f"data/coverage/{daw}.json"
    return load(source)["rows"], load(decisions)["decisions"]


def names_by_action(without):
    """Every name each action has in the DAWs already decided, leaving one DAW out."""
    names = collections.defaultdict(set)
    reaper = {str(r["id"]): r["name"].split(": ", 1)[-1] for r in load("data/sources/reaper-7-86-main.json")["rows"]}
    for key, d in load("data/coverage/reaper.json")["decisions"].items():
        if "action" in d:
            names[d["action"]].add(reaper[key])
    for daw in ["live", "logic"] + [d["id"] for d in load("data/coverage/daws.json")["daws"]]:
        if daw == without:
            continue
        rows, decisions = source_and_decisions(daw)
        function = {r["key"]: r["function"] for r in rows}
        for key, d in decisions.items():
            if "action" in d and not d.get("also"):
                names[d["action"]].add(function[key])
    return names


def draft(daw, minimum):
    """(row, best action, its name, score) for each row with a key; action None below the minimum."""
    rows, _ = source_and_decisions(daw)
    known = [(action, name, words(name)) for action, names in sorted(names_by_action(daw).items()) for name in sorted(names)]
    weight = weigher([w for _, _, w in known])
    out = []
    for row in rows:
        if not row.get("chords"):
            continue
        mine = words(row["function"])
        best = max(((score(mine, w, weight), a, n) for a, n, w in known), key=lambda x: x[0])
        out.append((row, best[1] if best[0] >= minimum else None, best[2], best[0]))
    return out


def print_draft(daw, minimum):
    for row, action, name, s in draft(daw, minimum):
        print(f"# {s:.2f}  {row['mac_text']}  =  {name}\n{row['key']} => {action}" if action else f"# no match: {row['key']}")


def print_score(daw):
    _, decisions = source_and_decisions(daw)
    others = names_by_action(daw)
    print(f"{daw}: how the draft compares with the decisions already made")
    for minimum in (0.5, 0.6, 0.7, 0.8, 0.9):
        right = wrong = 0
        for row, action, _, _ in draft(daw, minimum):
            d = decisions.get(row["key"], {})
            if action:
                ok = action == d.get("action") or action in d.get("also", [])
                right, wrong = right + ok, wrong + (not ok)
        total = sum(1 for d in decisions.values() if d.get("action") in others)
        print(f"  min {minimum}: {right} of {right + wrong} suggestions agree; {total} rows share an action with another DAW")


def table(title, head, rows):
    print(f"\n## {title}\n\n{len(rows)} pairs.\n")
    if rows:
        print("| " + " | ".join(head) + " |\n|" + " --- |" * len(head))
        for r in rows:
            print("| " + " | ".join(str(c).replace("|", "\\|") for c in r) + " |")


def main(minimum):
    label = {a["id"]: a["label"] for a in load("data/actions.json")["actions"]}
    presets = {d: load(f"data/presets/{d}/macos.json")["actions"] for d in DAWS}
    commands = load("data/export/reaper_actions.json")["actions"]
    reaper = load("data/sources/reaper-7-86-main.json")["rows"]
    bag = {i: words(label[i]) for i in label}
    weight = weigher(list(bag.values()))
    keyed = {d: {i for i, e in presets[d].items() if "keys" in e} for d in DAWS}
    show = lambda d, i: f"`{i}` {label[i]} ({presets[d][i]['keys']}{', ' + presets[d][i]['context'] if 'context' in presets[d][i] else ''})"
    print("# Suggested matches\n\nMade by `tools/coverage/suggest.py`. Names only: check each pair before you use it.")
    for a, b in itertools.combinations(DAWS, 2):
        rows = []
        for i in keyed[a] - keyed[b]:
            for j in keyed[b] - keyed[a]:
                s = score(bag[i], bag[j], weight)
                if s >= minimum:
                    rows.append((f"{s:.2f}", show(a, i), show(b, j)))
        table(f"{a} and {b}", ["Score", a, b], sorted(rows, key=lambda r: (-float(r[0]), r[1], r[2])))
    taken = set(commands.values())
    rows = []
    names = [(r, words(r["name"])) for r in reaper if r["id"] not in taken]
    for i in sorted(set().union(*keyed.values()) - set(commands)):
        best = max(((score(bag[i], w, weight), r) for r, w in names), key=lambda x: x[0])
        if best[0] >= minimum:
            rows.append((f"{best[0]:.2f}", f"`{i}` {label[i]}", f"{best[1]['id']}: {best[1]['name']}"))
    table("Reaper commands with no default key", ["Score", "Action", "Reaper command"], sorted(rows, key=lambda r: (-float(r[0]), r[1])))


def selftest():
    one = lambda w: 1.0
    assert words("Show/Hide Mixer") == words("Toggle Mix window") - {"window"}
    assert words("Open /Close Score Editor") == words("Toggle Score Editor")
    assert score(words("Close Project"), words("Open Project"), one) == 0
    assert words("Save Project as") != words("Save Session")
    assert score(words("Zoom in horizontally"), words("Zoom out horizontally"), one) == 0
    assert score(words("Select next track"), words("Select previous track"), one) == 0
    assert score(words("Split selected regions"), words("Split Selected Clips"), one) == 1
    assert score(words("Delete track"), words("Delete clip"), one) == 0
    print("ok")


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        selftest()
    else:
        value = lambda flag, default: sys.argv[sys.argv.index(flag) + 1] if flag in sys.argv else default
        minimum = float(value("--min", "0.6"))
        if "--draft" in sys.argv:
            print_draft(value("--draft", ""), minimum)
        elif "--score" in sys.argv:
            print_score(value("--score", ""))
        else:
            main(minimum)
