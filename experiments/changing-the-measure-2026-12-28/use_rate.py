"""How much published work ever gets a user its owner is unrelated to, and how long that takes (crates.io).

Input: the cache folder that c1_crates_calibration.build() writes (WGlynn/ETM, experiments/) from a crates.io db-dump.
Population: packages created by 2021-07-01, so each has had about five years. "Unrelated" means no owner in common,
using owners as of the dump. Run: python use_rate.py <cache folder>
"""
import json, sys, numpy as np, datetime as dt
D = sys.argv[1]
e = np.load(D + "/edges.npy"); cr = dict(np.load(D + "/created.npy").tolist())
ow = {int(k): set(v) for k, v in json.load(open(D + "/owners.json")).items()}
ind = {}
for s, d, t in e.tolist():
    a, b = ow.get(s), ow.get(d)
    if a and b and not (a & b) and t < ind.get(d, 1 << 60): ind[d] = t
cut = dt.date(2021, 7, 1).toordinal()
pop = [c for c, t in cr.items() if t <= cut]
noown = sum(1 for c in pop if not ow.get(c))
print("packages created by 2021-07-01:", len(pop), "without a known owner:", noown)
lag = np.array([max(0, ind[c] - cr[c]) for c in pop if c in ind]); n = len(pop)
print("ever used by an unrelated owner:", len(lag), round(len(lag)/n, 4), "median days", np.median(lag))
for name, u in [("1 year", (lag <= 365).sum()/n), ("3 years", (lag <= 1095).sum()/n), ("ever (5+ years)", len(lag)/n)]:
    print(f"{name:16s} share of packages with an unrelated user {u:.3f} | ring share of all work needed to hold half of what passes {u/(1+u):.3f}")
