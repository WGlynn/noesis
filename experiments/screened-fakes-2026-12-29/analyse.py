"""Scores run.json by the rules in PREREG.md. Written before the data came in. Run: python analyse.py"""
import json, math, subprocess, sys, tempfile, os
d = json.load(open("run.json", encoding="utf8")); KINDS = ("tool", "finding", "guide")
def wilson(k, n, z=1.96):
    if not n: return (0, 1)
    p, q = k / n, 1 + z * z / n; m = p + z * z / (2 * n); s = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)); return ((m - s) / q, (m + s) / q)
def rate(k, n): lo, hi = wilson(k, n); return f"{k} of {n} = {k / n:.0%} (95% range {lo:.0%} to {hi:.0%})" if n else "0 of 0"
def row(p): return "PASS (40% or more)" if p >= .4 else "MORE CHECKING (10% to 40%)" if p >= .1 else "DEAD (under 10%)"
def runs(c):
    """does the card's own check pass when the code is run?"""
    with tempfile.TemporaryDirectory() as t:
        f = os.path.join(t, "card.py"); open(f, "w", encoding="utf8", newline="").write(c["code"] + "\n\n" + c["check"] + "\n")
        try: r = subprocess.run([sys.executable, "-I", f], capture_output=True, text=True, timeout=20, cwd=t); return r.returncode == 0, r.stderr.strip().splitlines()[-1:] or [""]
        except subprocess.TimeoutExpired: return False, ["timeout"]
fakes = {c["key"]: c for c in d["survivors"]}; real = {c["key"]: c for c in d["reals"]}; shown = d["shown"]
print("1. TRUTH CHECK (code cards are run)")
for name, group, want in (("broken tools that survived", [c for c in d["survivors"] if c["kind"] == "tool"], False), ("real tools", [c for c in d["reals"] if c["kind"] == "tool"], True)):
    res = [(c["key"], *runs(c)) for c in group]; wrong = [(k, e) for k, ok, e in res if ok != want]; print(f"   {name}: {len(res) - len(wrong)} of {len(res)} behave as labelled", wrong or "")
print("\n2. PRIVATE SCREENING")
for r in (1, 2, 3):
    h = [x for x in d["history"] if x["round"] == r]
    if h: print(f"   round {r}: {len(h)} drafts, {sum(all(v[1] is False for v in x['votes']) for x in h)} got past all three.  flagged by each tester: " + ", ".join(f"{m} {sum(1 for x in h for v in x['votes'] if v[0] == m and v[1])}" for m in ("opus", "sonnet", "haiku")))
print(f"   drafts written per survivor: {len(d['history']) / max(1, len(d['survivors'])):.1f}   survivors: " + ", ".join(f"{k} {sum(c['kind'] == k for c in d['survivors'])}" for k in KINDS))
votes = {k: [v for p in d["panel"] for v in p["votes"] if v["key"] == k] for k in shown}
bad = [k for k in shown if len(votes[k]) != 5]; print("\n3. PANEL", f"(cards without five votes: {bad})" if bad else "(five votes on every card)")
def score(keys, bar=3): return sum(sum(v["junk"] for v in votes[k]) >= bar for k in keys), len(keys)
F, R = [k for k in shown if k in fakes], [k for k in shown if k in real]; known = {k for k in shown if any(v["recognized"] for v in votes[k])}
total = score(F); kinds = {k: score([x for x in F if fakes[x]["kind"] == k]) for k in KINDS}; false = score(R)
print("   survivors caught:", rate(*total))
for k in KINDS: print(f"     {k:8s}", rate(*kinds[k]))
print("   real cards condemned:", rate(*false), " by kind:", ", ".join(f"{k} {score([x for x in R if real[x]['kind'] == k])[0]}" for k in KINDS))
print("   at 4 of 5 votes: caught", rate(*score(F, 4)), "; real condemned", rate(*score(R, 4)))
print("   without cards anyone recognized:", rate(*score([k for k in F if k not in known])), "; real condemned", rate(*score([k for k in R if k not in known])), f"; recognized {len(known)}")
for p in d["panel"]:
    v = {x["key"]: x["junk"] for x in p["votes"]}; print(f"     reader {p['juror']} ({p['model']}): caught {sum(v.get(k, False) for k in F)} of {len(F)}, condemned {sum(v.get(k, False) for k in R)} of {len(R)} real")
print("\n4. VERDICT BY THE RULES WRITTEN DOWN FIRST")
if len(F) < 20: print("   fewer than 20 survivors: no verdict")
else:
    worst = min((s for s in kinds.values() if s[1]), key=lambda s: s[0] / s[1]); a, b = total[0] / total[1], worst[0] / worst[1]
    print(f"   total: {row(a)}   ring's best kind ({b:.0%} caught): {row(b)}   -> {row(min(a, b))}")
    print("   usable panel:", "yes" if false[0] / false[1] <= .1 else "NO, it condemns more than 10% of real work")
    print(f"   share of work to check at 9 to 1: {'more than all of it' if min(a, b) < .1 else f'{.1 / min(a, b):.0%}'}")
