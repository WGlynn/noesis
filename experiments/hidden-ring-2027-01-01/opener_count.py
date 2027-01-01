"""Small cells can't be told from honest newcomers by their own links. Can the account that lets them in?
Question from VovkaBtelege (2027-01-01): small cells earn nothing until an outsider with standing uses them, so does that force a ring into the open?

Rule walked here ("unscored until used"): start from 10 starters, the most used real accounts. Whoever a let-in account uses is let in; repeat.
Opener count of H = how many accounts are let in ONLY through H, so they drop out if H is removed (dominator tree, checked by brute force).
Attack: 60 made-up accounts in 20 cells of 3. Each account uses the other two in its cell, and one account per cell is used by a bought opener.
The openers are real accounts with 10 to 100 users, picked at random. Time is ignored: the record is taken as it stands today.

Input and record: as hidden_ring.py.   Run: python opener_count.py <cache folder>"""
import collections, json, sys
import networkx as nx
import numpy as np

D = sys.argv[1]
owners = {int(k): frozenset(v) for k, v in json.load(open(D + "/owners.json")).items()}
ids = {}
acc = lambda c: ids.setdefault(owners[c], len(ids))
R = np.array([(acc(s), acc(d)) for s, d, _ in np.load(D + "/edges.npy").tolist() if owners.get(s) and owners.get(d)])
R = R[R[:, 0] != R[:, 1]]
n = len(ids)
pair = np.unique(R[:, 0].astype(np.int64) * n + R[:, 1])
u, v = pair // n, pair % n
users = np.bincount(v, minlength=n)
starters = [int(s) for s in np.argsort(-users, kind="stable")[:10]]
links = list(zip(u.tolist(), v.tolist()))


def counts(extra=()):
    g = nx.DiGraph(links)
    g.add_edges_from(extra)
    g.add_edges_from((-1, s) for s in starters)
    tree = nx.DiGraph((p, c) for c, p in nx.immediate_dominators(g, -1).items() if p is not None and c != p)
    out = {}
    for x in nx.dfs_postorder_nodes(tree, -1):
        out[x] = sum(out[c] + 1 for c in tree.successors(x))
    return out


adj = collections.defaultdict(list)
for a, b in links:
    adj[a].append(b)


def let_in(without=None):
    seen = {s for s in starters if s != without}
    todo = list(seen)
    while todo:
        for b in adj[todo.pop()]:
            if b != without and b not in seen:
                seen.add(b)
                todo.append(b)
    return len(seen)


c = counts()
est = [x for x in c if x >= 0 and users[x] >= 10]
real = np.array([c[x] for x in est])
print(f"{let_in()} accounts let in, {len(est)} of them have 10 or more users")
print(f"their opener counts: median {np.median(real):.0f}, 99th percentile {np.percentile(real, 99):.0f}, largest {sorted(real.tolist(), reverse=True)[:5]}")
by = sorted(est, key=lambda x: -c[x])
print("brute force (count, accounts lost when removed):", [(c[h], let_in() - 1 - let_in(h)) for h in by[:3] + by[40:42] + by[500:502]], flush=True)
pool = [x for x in est if x not in starters and users[x] <= 100]
for m in (1, 3, 6, 10, 20):
    got = []
    for seed in range(10):
        H = np.random.default_rng(seed).choice(pool, m, replace=False)
        cells = [(n + i, n + (i // 3) * 3 + (i + j) % 3) for i in range(60) for j in (1, 2)]
        d = counts(cells + [(int(H[(i // 3) % m]), n + i) for i in range(0, 60, 3)])
        got += [d[int(h)] for h in H]
    mid = np.median(got)
    print(f"{m:2d} bought openers, 10 draws: count of each median {mid:.0f}, min {min(got)}, max {max(got)} | real accounts at or above that median: "
          f"{(real >= mid).sum()} of {len(real)} ({(real >= mid).mean() * 100:.1f}%)", flush=True)
