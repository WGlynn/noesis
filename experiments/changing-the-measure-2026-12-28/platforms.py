"""Boardy's property rule for outside records (2026-12-28), checked on crates.io: admit records that are publicly readable, tied to a
key the person holds, and paid for by someone with no stake in Noesis. Do the qualifying records sit on one platform, and are
they tied to a key? Then: what is a bought first-user seat worth while there are few of them?

Run: python platforms.py <cache> <db-dump.tar.gz>   sections 1 and 3 (about 1 minute)
     python platforms.py <cache> <db-dump.tar.gz> keys   adds section 2, 200 calls to the GitHub API through gh
"""
import collections, concurrent.futures as cf, csv, json, re, subprocess, sys, tarfile
from math import comb
import numpy as np
csv.field_size_limit(1 << 30)
D, DUMP = sys.argv[1], sys.argv[2]
ow = {int(k): set(v) for k, v in json.load(open(D + "/owners.json")).items()}
used = {d for s, d, t in np.load(D + "/edges.npy").tolist() if ow.get(s) and ow.get(d) and not (ow[s] & ow[d])}
rows = lambda f: csv.DictReader(l.decode("utf-8", "replace") for l in f)
repo, gh = {}, None
with tarfile.open(DUMP, "r|gz") as T:
    for m in T:
        b = m.name.split("/")[-1]
        if b == "crates.csv": repo = {int(x["id"]): (x["repository"] or "").strip() for x in rows(T.extractfile(m))}
        elif b == "users.csv":
            ids = [x["gh_id"] for x in rows(T.extractfile(m))]; gh = (len(ids), sum(1 for i in ids if i and not i.startswith("-")))
        if repo and gh: break
def host(u):
    h = re.match(r"(?:https?|git|ssh)(?:\+\w+)?://(?:[^@/]*@)?([^/:]+)", u.lower())
    return h.group(1).removeprefix("www.") if h else "none given"
q = [d for d in repo if d in used]
c = collections.Counter(host(repo[d]) for d in q)
print("1. Where the records live")
print(f"   crates.io accounts: {gh[0]:,}, with a GitHub account number: {gh[1]:,} ({gh[1]/gh[0]:.1%})")
print(f"   packages with an unrelated user: {len(q):,}; code hosted at: " + ", ".join(f"{h} {n/len(q):.1%}" for h, n in c.most_common(5)))

if sys.argv[3:] == ["keys"]:
    print("\n2. Is the work tied to a key the person holds? The newest 30 commits of 200 repositories, one per owner")
    by = {}
    for d in q:
        m = re.match(r"https?://(?:www\.)?github\.com/([\w.-]+)/([\w.-]+)", repo[d])
        if m: by.setdefault(min(ow[d]), f"{m.group(1)}/{m.group(2).removesuffix('.git')}")
    names = sorted(set(by.values())); pick = [names[i] for i in np.random.default_rng(1).permutation(len(names))[:200]]
    def look(r):
        p = subprocess.run(["gh", "api", f"repos/{r}/commits?per_page=30"], capture_output=True, text=True, encoding="utf-8")
        if p.returncode: return None
        x = json.loads(p.stdout)
        # GitHub signs merges and edits made on its website with its own key; those carry the committer login web-flow
        site = sum(bool(i["commit"]["verification"]["verified"]) and (i.get("committer") or {}).get("login") == "web-flow" for i in x)
        return len(x), sum(bool(i["commit"]["verification"]["verified"]) for i in x) - site, site
    with cf.ThreadPoolExecutor(8) as ex: r = [x for x in ex.map(look, pick) if x and x[0]]
    n = sum(x[0] for x in r)
    print(f"   {len(r)} of 200 answered, {n:,} commits: signed with the person's own key {sum(x[1] for x in r)/n:.1%}, signed by GitHub itself {sum(x[2] for x in r)/n:.1%}, unsigned {1-sum(x[1]+x[2] for x in r)/n:.1%}")
    print(f"   repositories with no commit signed by a person's own key: {sum(x[1] == 0 for x in r)/len(r):.0%}")

print("\n3. What a bought seat is worth. A ring holds m of n seats. One vouches for junk, five auditors are drawn from the other seats,")
print("   three can pass it. A miss costs that seat. Chance the ring gets junk through before it runs out:")
def one(m, n): r, h = m - 1, n - m; return sum(comb(r, i) * comb(h, 5 - i) for i in (3, 4, 5)) / comb(r + h, 5)
def ever(m, n):
    p = 1
    while m >= 4: p *= 1 - one(m, n); m -= 1; n -= 1
    return 1 - p
for n in (10, 20, 50, 100, 300): print(f"   {n:3d} seats: " + ", ".join(f"ring of {m} {ever(m, n):.1%}" for m in (3, 4, 5, 10, 20) if m <= n / 2))
print("   seats needed to keep it under 1%: " + ", ".join(f"ring of {m}: {next(n for n in range(2 * m, 9999) if ever(m, n) < .01)}" for m in (5, 10, 20)))
print("   If a miss costs nothing, the ring can keep trying, and with four seats or more it gets through in the end.")
