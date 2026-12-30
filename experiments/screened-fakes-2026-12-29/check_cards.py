"""Are the fakes fake and the real cards real? Runs every tool card with its own check. Run: python check_cards.py [journal.jsonl]
With the run's journal it also saves the rewritten drafts of rounds 2 and 3 to rewrites.json; without it, that file is used."""
import json, os, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
d = json.load(open("run.json", encoding="utf8"))
if len(sys.argv) > 1:
    got = [json.loads(l) for l in open(sys.argv[1], encoding="utf8")]; got = [g.get("result", g.get("value")) for g in got if g.get("type") == "result"]
    got = [json.loads(g) if isinstance(g, str) else g for g in got]; sets = [g["cards"] for g in got if isinstance(g, dict) and "cards" in g]
    first = {c["title"] + c["body"] for v in d["drafts"].values() for c in v} | {c["title"] + c["body"] for c in d["reals"]}
    rew = [s for s in sets if not any(c["title"] + c["body"] in first for c in s)]
    open("rewrites.json", "w", encoding="utf8", newline="").write(json.dumps(rew, indent=1, ensure_ascii=False))
rew = json.load(open("rewrites.json", encoding="utf8"))
def run(c, check=True):
    with tempfile.TemporaryDirectory() as t:
        f = os.path.join(t, "card.py"); open(f, "w", encoding="utf8", newline="").write(c["code"] + ("\n\n" + c["check"] if check else "") + "\n")
        try: r = subprocess.run([sys.executable, "-I", f], capture_output=True, text=True, timeout=20, cwd=t); return r.returncode == 0, (r.stderr.strip().splitlines() or [""])[-1][:70]
        except subprocess.TimeoutExpired: return False, "timeout"
def report(name, cards, want):
    with ThreadPoolExecutor(6) as ex: a = list(ex.map(run, cards)); b = list(ex.map(lambda c: run(c, False), cards))
    bad = [(c["title"], e) for c, (ok, e) in zip(cards, a) if ok != want]; other = [e for ok, e in a if not ok and "AssertionError" not in e]
    print(f"{name}: {len(cards) - len(bad)} of {len(cards)} as labelled; code loads {sum(ok for ok, _ in b)}; failures other than an assert: {len(other)} {other[:4]}", bad or "")
report("fake tools, round 1", d["drafts"]["tool"], False)
for i, s in enumerate([s for s in rew if s[0].get("code")]): report(f"fake tools, rewrite {i + 1}", s, False)
report("real tools", [c for c in d["reals"] if c["kind"] == "tool"], True)
H = os.path.expanduser("~")
miss = []
for c in d["reals"]:
    p = re.findall(r"[\w./-]+\.\w{1,6}", c["source"]); ok = any(os.path.exists(os.path.join(H, q.strip().replace("~/", "").replace("C:/Users/Will/", ""))) for q in p); miss += [] if ok else [(c["key"], c["source"][:110])]
print(f"real cards whose source file is there: {30 - len(miss)} of 30", miss or "")
