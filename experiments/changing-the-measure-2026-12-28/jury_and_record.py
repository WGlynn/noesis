"""Two checks of Boardy's third rule on crates.io, 2025. A first use = an owner starts using a package by an unrelated owner.

1. If auditors must come from people who already used OTHER packages by the same author, how often are there five of them?
2. How many first uses are of packages that are already widely used, so a true "I used this" says little?
Same cache and same owner rule as honest_vouchers.py. Run: python jury_and_record.py <cache>
"""
import bisect, collections, datetime as dt, json, sys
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
lo, hi = dt.date(2025, 1, 1).toordinal(), dt.date(2026, 1, 1).toordinal()

users = collections.defaultdict(list)       # package -> days of first use, one per owner
by_author = collections.defaultdict(list)   # author -> (day, user, package)
for (o, d), t in first.items():
    users[d].append(t)
    by_author[min(ow[d])].append((t, o, d))
for v in users.values(): v.sort()
for v in by_author.values(): v.sort()

def pool(author, package, before, need=5, skip=None):
    """True if at least `need` owners had used a different package by this author before the day."""
    seen = set()
    for t, o, d in by_author.get(author, ()):
        if t >= before: break
        if d != package and o != skip:
            seen.add(o)
            if len(seen) >= need: return True
    return False

new = [(d, t) for d, t in cr.items() if lo <= t < hi and ow.get(d)]
ok = sum(pool(min(ow[d]), d, t) for d, t in new)
print(f"New packages in 2025 with a known owner: {len(new):,}. Author already had 5 unrelated users of other work: {ok:,} ({ok/len(new):.1%})")

fu = [(o, d, t) for (o, d), t in first.items() if lo <= t < hi]
rank = [bisect.bisect_left(users[d], t) for o, d, t in fu]
early = [(o, d, t) for (o, d, t), r in zip(fu, rank) if r == 0]
ok = sum(pool(min(ow[d]), d, t, skip=o) for o, d, t in early)
print(f"Packages getting their first unrelated user in 2025: {len(early):,} uses. Five earlier users of the author's other work: {ok:,} ({ok/len(early):.1%})")

print(f"First uses in 2025: {len(fu):,}. Share going to packages that already had this many unrelated users:")
r = np.array(rank)
for k in (1, 10, 100, 1000):
    print(f"   {k:5,}+ : {(r >= k).mean():.1%}")
