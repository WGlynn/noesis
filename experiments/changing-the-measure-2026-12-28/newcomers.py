"""Boardy's answer for the newcomer (2026-12-28), checked on crates.io: a first claim stays unscored until an outside
user who has standing depends on it, and auditors are drawn only from people with no path to the claimant.

"Use" = an owner builds on a package by an unrelated owner. "Has standing" = an unrelated owner had already used
something of theirs. Same cache and owner rule as honest_vouchers.py. Run: python newcomers.py <cache>
"""
import collections, datetime as dt, json, sys
import numpy as np, scipy.sparse as sp
from scipy.sparse.csgraph import connected_components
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
end = max(first.values())
users = collections.defaultdict(list)
stands = {}                                  # owner -> day an unrelated owner first used something of theirs
for (o, d), t in first.items():
    users[d].append((t, o))
    for a in ow[d]: stands[a] = min(t, stands.get(a, 1 << 60))
for v in users.values(): v.sort()

print("1. First packages: every owner's first, made in 2022, watched for three years")
began = {}
for d, t in cr.items():
    for a in ow.get(d, ()): began[a] = min(t, began.get(a, 1 << 60))
new = [d for d, t in cr.items() if day(2022) <= t < day(2023) and ow.get(d) and all(began[a] == t for a in ow[d])]
W = 3 * 365
got = [d for d in new if users.get(d) and users[d][0][0] - cr[d] <= W]
hold = lambda o, t: stands.get(o, 1 << 60) < t
st = {}
for d in got:
    q = [t for t, o in users[d] if t - cr[d] <= W and hold(o, t)]
    if q: st[d] = q[0] - cr[d]
fs = sum(hold(users[d][0][1], users[d][0][0]) for d in got)
n = len(new)
print(f"   {n:,} first packages. Ever used by an unrelated owner: {len(got):,} ({len(got)/n:.1%})")
print(f"   first such user already had standing: {fs:,} ({fs/len(got):.0%} of those used)")
print(f"   any user with standing within three years: {len(st):,} ({len(st)/n:.1%}); median wait {np.median(list(st.values())):.0f} days")

print("\n2. Same question by calendar year of the first package, one year of watching: does it depend on how many already have standing?")
for y in range(2015, 2025):
    c = [d for d, t in cr.items() if day(y) <= t < day(y + 1) and ow.get(d) and all(began[a] == t for a in ow[d])]
    u = [d for d in c if users.get(d) and users[d][0][0] - cr[d] <= 365]
    h = sum(any(t - cr[d] <= 365 and hold(o, t) for t, o in users[d]) for d in u)
    print(f"   {y}: {len(c):6,} first packages, used {len(u)/len(c):5.1%}, used by someone with standing {h/len(c):5.1%}; owners with standing on Jan 1: {sum(v < day(y) for v in stands.values()):,}")

print("\n3. Who is left to audit? Uses up to the end of 2024 as the vouch graph; claimants = authors of packages first used in 2025")
ids = {}
def nid(o): return ids.setdefault(o, len(ids))
rank = {}
for d, v in users.items():
    for i, (t, o) in enumerate(v): rank[(o, d)] = i
cut = day(2025)
claims = [(d, v[0][1]) for d, v in users.items() if cut <= v[0][0] < day(2026)]
for name, keep in (("all uses", lambda r: True), ("only each package's first 10 users", lambda r: r < 10)):
    ij = [(nid(o), nid(min(ow[d]))) for (o, d), t in first.items() if t < cut and keep(rank[(o, d)])]
    for d, u in claims: nid(u); nid(min(ow[d]))
    N = len(ids); I, J = np.array(ij).T
    G = sp.csr_matrix((np.ones(len(I), np.int32), (I, J)), shape=(N, N)); G = ((G + G.T) > 0).astype(np.int32)
    holders = np.zeros(N, bool)
    for o, t in stands.items():
        if t < cut and o in ids: holders[ids[o]] = True
    H = holders.sum()
    _, lab = connected_components(G, directed=False)
    big = np.bincount(lab[holders]).argmax()
    print(f"   {name}: {H:,} owners with standing; {(lab[holders] == big).sum()/H:.1%} are in one connected group, {(lab[holders] != big).sum():,} are not")
    rng = np.random.default_rng(1); pick = rng.permutation(len(claims))[:400]
    out = {1: [], 2: [], 3: [], "path": []}
    for i in pick:
        d, u = claims[i]; c, u = ids[min(ow[d])], ids[u]
        near = np.zeros(N, np.int32); near[[c, u]] = 1       # the claimant plus the one new user
        front = near.copy(); front[u] = 0
        # distance 1: the claimant's own links plus the new user
        near = ((G @ front + near) > 0).astype(np.int32)
        out[1].append((holders & (near == 0)).sum() / H)
        for k in (2, 3):
            near = ((G @ near + near) > 0).astype(np.int32); out[k].append((holders & (near == 0)).sum() / H)
        out["path"].append((holders & (lab != lab[c]) & (lab != lab[u])).sum())
    for k in (1, 2, 3): print(f"      nobody within {k} step{'s' * (k > 1)}: median {np.median(out[k]):.1%} of them left")
    print(f"      no path at all: median {np.median(out['path']):.0f} people left; the rule finds nobody new to exclude for {np.mean(np.array(out['path']) > H/2):.0%} of claims")

print("\n4. The rule run forward: standing comes only from a use by someone who already has it, starting from a seed group")
ev = sorted((t, o, tuple(ow[d]), d) for (o, d), t in first.items())
seeds_all = sorted(a for a, t in stands.items() if t < day(2015))
cohort = set(new)
def run(seeds, carry):
    """carry: a use by someone without standing is kept, and counts from the day that user gets standing."""
    S = {a: 0 for a in seeds}; wait = collections.defaultdict(list); opened = {}
    for t, o, au, d in ev:
        todo = [(o, au, d)]
        while todo:
            o1, au1, d1 = todo.pop()
            if o1 not in S:
                if carry: wait[o1].append((au1, d1))
                continue
            opened.setdefault(d1, t)
            for a in au1:
                if a not in S:
                    S[a] = t; todo += [(a, x, y) for x, y in wait.pop(a, [])]
    inside = sum(t < day(2026) for t in S.values())
    c = sum(d in opened and opened[d] - cr[d] <= W for d in cohort)
    return inside, c
loose = sum(t < day(2026) for t in stands.values())
print(f"   any unrelated use counts: {loose:,} owners have standing by the end of 2025; 2022 first packages opened within three years: {len(got):,}")
for name, seeds in ((f"all {len(seeds_all)} owners who had standing by 2015", seeds_all), ("10 of those, drawn at random", list(np.random.default_rng(2).choice(seeds_all, 10, replace=False))), ("nobody", []), ("control, everyone", list(began))):
    for carry in (False, True):
        a, b = run([str(x) for x in seeds], carry)
        print(f"   seed = {name}; {'earlier uses kept' if carry else 'user must have standing at the time'}: {a:,} owners ({a/loose:.0%}), first packages {b:,} ({b/len(new):.1%})")

print("\n5. How much is there to check if only the use that opens a claim is audited?")
lo, hi = day(2025), day(2026)
tot = sum(lo <= t < hi for t in first.values()); op = len(claims)
H = sum(v < lo for v in stands.values())
print(f"   2025: {op:,} opening uses of {tot:,} ({op/tot:.1%}). Five auditors on every one: {5*op:,} reviews, {5*op/H:.1f} per owner with standing that year")
print("   stake that makes junk a losing bet when a share q is caught, (1-q)/q: " + ", ".join(f"q={q:.0%}: {(1-q)/q:.2f}" for q in (0.1, 0.6, 0.75, 0.9)))
print(f"   last use in the data: {dt.date.fromordinal(end)}")
