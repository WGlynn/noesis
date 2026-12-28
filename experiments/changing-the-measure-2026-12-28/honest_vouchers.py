"""If building on a package is a vouch, how many would honest crates.io owners make in a year?

Counts, for each owner and year, the packages by unrelated owners that they built on for the first time. A crate with
several owners is counted under its lowest owner id. Same cache as use_rate.py. Run: python honest_vouchers.py <cache>
"""
import collections, datetime as dt, json, sys
import numpy as np
D = sys.argv[1]
e = np.load(D + "/edges.npy")
ow = {int(k): set(v) for k, v in json.load(open(D + "/owners.json")).items()}
first = {}
for s, d, t in e.tolist():
    a, b = ow.get(s), ow.get(d)
    if a and b and not (a & b):
        k = (min(a), d)
        if t < first.get(k, 1 << 60): first[k] = t
for year in (2024, 2025):
    lo, hi = dt.date(year, 1, 1).toordinal(), dt.date(year + 1, 1, 1).toordinal()
    c = collections.Counter(o for (o, d), t in first.items() if lo <= t < hi)
    n = np.array(sorted(c.values(), reverse=True)); tot = n.sum()
    print(f"{year}: {len(n):,} owners, {tot:,} first uses of someone else's package; median {np.median(n):.0f} per owner, max {n[0]}")
    for k in (10, 50, 100, 800):
        print(f"   owners with {k}+: {(n >= k).sum():,} ({(n >= k).mean():.1%}), making {n[n >= k].sum()/tot:.0%} of all first uses")

# Review load if every new package were judged by 5 drawn standing holders. "Holder" = an owner whose package an
# unrelated owner had used by the end of 2025.
cr = dict(np.load(D + "/created.npy").tolist())
lo, hi = dt.date(2025, 1, 1).toordinal(), dt.date(2026, 1, 1).toordinal()
new = sum(lo <= t < hi for t in cr.values())
holders = {min(ow[d]) for (o, d), t in first.items() if t < hi}
print(f"2025: {new:,} new packages, {len(holders):,} holders, so 5 draws per package is {5 * new / len(holders):.0f} reviews per holder")
