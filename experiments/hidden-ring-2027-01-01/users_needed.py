"""If a newcomer's work must be used by N different accounts before it counts, how many honest newcomers get through?
Real record: crates.io packages created by 2021-07-01. User = an owner set that shares nobody with the package's owners and has a package depending on it.
Whether those users have standing is not checked, so the true share is lower. Private use is not visible, so real use is higher.
Input: as hidden_ring.py.   Run: python users_needed.py <cache folder>"""
import collections, datetime as dt, json, sys
import numpy as np

D = sys.argv[1]
owners = {int(k): frozenset(v) for k, v in json.load(open(D + "/owners.json")).items()}
created = dict(np.load(D + "/created.npy").tolist())
packages = [p for p, t in created.items() if t <= dt.date(2021, 7, 1).toordinal()]
wanted = set(packages)
first = collections.defaultdict(dict)  # package -> user -> first day of use
for user, used, day in np.load(D + "/edges.npy").tolist():
    a, b = owners.get(user), owners.get(used)
    if used in wanted and a and b and not (a & b):
        first[used][a] = min(day, first[used].get(a, day))
print(f"{len(packages)} packages; share with at least N unrelated users")
for name, days in (("first year", 365), ("three years", 1095), ("ever (5+ years)", 10**9)):
    n = np.array([sum(t - created[p] <= days for t in first[p].values()) if p in first else 0 for p in packages])
    print(f"{name:16s}" + "  ".join(f"N={k}: {(n >= k).mean() * 100:4.1f}%" for k in (1, 2, 3, 4, 9, 12)))
