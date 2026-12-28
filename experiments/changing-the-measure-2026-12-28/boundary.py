"""Boardy's answer for day one (2026-12-28), checked on crates.io: nobody inside is first, so the first standing comes in from
outside, claimed by whoever controls an account with an older record. How many such claims does it take to start, what should
the record have to show, and does a longer distance to the auditors cost a ring anything?

Launch is set at 1 January 2020. Records before that day are evidence for a claim and nothing else; only uses after it count.
Same cache and owner rule as newcomers.py. Run: python boundary.py <cache>  (about 4 minutes)
"""
import collections, datetime as dt, json, math, sys
import numpy as np
D = sys.argv[1]
e = np.load(D + "/edges.npy")
ow = {int(k): set(v) for k, v in json.load(open(D + "/owners.json")).items()}
cr = {int(k): int(v) for k, v in np.load(D + "/created.npy").tolist()}
first = {}
for s, d, t in e.tolist():
    a, b = ow.get(s), ow.get(d)
    if a and b and not (a & b):
        k = (min(a), d)
        if t < first.get(k, 1 << 60): first[k] = t
day = lambda y: dt.date(y, 1, 1).toordinal()
L = day(2020)
began, used, outside = {}, {}, collections.defaultdict(set)
for d, t in cr.items():
    for a in ow.get(d, ()): began[a] = min(t, began.get(a, 1 << 60))
for (o, d), t in first.items():
    for a in ow[d]:
        used[a] = min(t, used.get(a, 1 << 60))
        if t < L: outside[a].add(o)
hist = sorted(a for a, t in began.items() if t < L)
set_hist = set(hist)
withuse = sorted(a for a in hist if used.get(a, 1 << 60) < L)
print("1. What an outside record shows on launch day")
print(f"   {len(hist):,} owners had published something; {len(withuse):,} ({len(withuse)/len(hist):.1%}) had ever had an unrelated user;"
      f" {sum(len(outside[a]) >= 5 for a in hist):,} ({sum(len(outside[a]) >= 5 for a in hist)/len(hist):.1%}) had five")

ev = sorted((t, o, tuple(ow[d]), d) for (o, d), t in first.items() if t >= L)
marks = [L + 90, L + 365, L + 2 * 365, L + 5 * 365]
def run(seeds, carry):
    S = set(seeds); wait = collections.defaultdict(list); out = []; m = 0; seven = None
    for t, o, au, d in ev:
        while m < len(marks) and t >= marks[m]: out.append(len(S)); m += 1
        if m == len(marks): break
        todo = [(o, au)]
        while todo:
            o1, au1 = todo.pop()
            if o1 not in S:
                if carry: wait[o1].append(au1)
                continue
            for a in au1:
                if a not in S:
                    S.add(a); todo += [(a, x) for x in wait.pop(a, [])]
        if seven is None and len(S) >= 7: seven = t - L
    return out + [len(S)] * (len(marks) - len(out)), seven
print("\n2. From k claims at launch: people with standing after 90 days, 1, 2 and 5 years (median of 40 random draws), and how often")
print("   there are 7 people within a year (a claimant, a first user and five auditors). Uses by people without standing are kept.")
print("   The claimants count among the 7, so from 7 claims up that share is 100% by definition; read the growth instead.")
for name, pool in (("any published record", hist), ("a record with an unrelated user", withuse), ("a record with five unrelated users", [a for a in hist if len(outside[a]) >= 5])):
    for k in (1, 2, 5, 10, 30):
        rng = np.random.default_rng(k); r = [run([pool[i] for i in rng.choice(len(pool), k, replace=False)], True) for _ in range(40)]
        med = np.median([x[0] for x in r], axis=0); ok = np.mean([x[1] is not None and x[1] <= 365 for x in r]); dead = np.mean([x[0][-1] == k for x in r])
        print(f"   {name}, k={k:2d}: " + ", ".join(f"{v:,.0f}" for v in med) + f"; seven within a year {ok:.0%}; never grew {dead:.0%}")
for name, seeds in (("nobody", []), ("everyone with a published record", hist)):
    x, seven = run(seeds, True); print(f"   control, {name}: " + ", ".join(f"{v:,}" for v in x))
print(f"   control, by hand: {len(set(hist) | {a for (o, d), t in first.items() if L <= t < marks[-1] and (o in set_hist) for a in ow[d]}):,} is the least the last number can be")

print("\n3. Distance to the auditors. A ring has 20 accounts with standing that never touched the claimant in public. Pools are the")
print("   medians from newcomers.py section 3 (6,956 owners with standing). Panel of five; the ring needs three.")
def three(p): return sum(math.comb(5, i) * p**i * (1 - p)**(5 - i) for i in (3, 4, 5))
for name, left in (("two steps, first ten users", .982 * 6956), ("three steps, first ten users", .700 * 6956), ("no path, first ten users", 429), ("two steps, all uses", .154 * 6956), ("three steps, all uses", .006 * 6956), ("no path, all uses", 19)):
    p = 20 / (left + 20)
    print(f"   {name}: {left:,.0f} honest people left, the ring is {p:.1%} of the pool and wins a panel {three(p):.2g} of the time")
