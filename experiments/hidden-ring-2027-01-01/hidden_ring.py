"""Can a fake ring be found from the record alone, without being told who or how many?
The measure (how much of a group's activity stays inside it) is from VovkaBtelege's blind scanner, 2026-12-31 / 2027-01-01.

Record: crates.io. Account = the set of owners of a package; link = a package depending on a package of another account, first time seen.
A made-up ring of 60 accounts is added. Each ring account makes IN links to its own cell of CELL accounts and OUT links to real
packages picked by how often they are used. No real account uses the ring. Groups come from Louvain on the links, with no size given.
inside = of the links a group RECEIVES, the share that comes from the group itself. Alarm = inside over 90%.
Not known: who is honest in the real data. The ring is invented; no known real ring was tested.

Input: the cache folder that c1_crates_calibration.build() writes (WGlynn/ETM, experiments/) from a crates.io db-dump.
Run: python hidden_ring.py <cache folder>   (networkx 3.6.1, about 25 s per run)"""
import json, sys
import networkx as nx
import numpy as np

D = sys.argv[1]
RING, IN = 60, 9
SETTINGS = [(30, 2, 60), (30, 27, 60), (1, 27, 60), (30, 2, 10), (30, 2, 5)]  # (Louvain resolution, OUT, CELL)
SEEDS = (1, 2, 3)

owners = {int(k): frozenset(v) for k, v in json.load(open(D + "/owners.json")).items()}
ids = {}
acc = lambda c: ids.setdefault(owners[c], len(ids))
real = np.array([(acc(s), acc(d)) for s, d, _ in np.load(D + "/edges.npy").tolist() if owners.get(s) and owners.get(d)])
real = real[real[:, 0] != real[:, 1]]
n0, n = len(ids), len(ids) + RING
busy = np.sort(np.bincount(real[:, 0], minlength=n0) + np.bincount(real[:, 1], minlength=n0))[::-1]
print(f"{n0} real accounts, {len(real)} links; links per account: median {int(np.median(busy))}, 60th busiest {busy[59]}", flush=True)

for res, out, cell in SETTINGS:
    for seed in SEEDS:
        r = np.random.default_rng(seed)
        a = np.repeat(np.arange(RING), IN)
        b = (a // cell) * cell + (a % cell + r.integers(1, cell, len(a))) % cell
        a2 = np.repeat(np.arange(RING), out)
        x = np.r_[real[:, 0], a + n0, a2 + n0]
        y = np.r_[real[:, 1], b + n0, r.choice(real[:, 1], len(a2))]
        pair, count = np.unique(np.minimum(x, y).astype(np.int64) * n + np.maximum(x, y), return_counts=True)
        g = nx.Graph()
        g.add_weighted_edges_from(zip((pair // n).tolist(), (pair % n).tolist(), count.tolist()))
        groups = nx.community.louvain_communities(g, seed=seed, resolution=res)
        k = len(groups)
        lab = np.full(n, -1)
        for i, s in enumerate(groups):
            lab[list(s)] = i
        size = np.array([len(s) for s in groups])
        got = np.bincount(lab[y], minlength=k)
        inside = np.bincount(lab[y][lab[x] == lab[y]], minlength=k) / np.maximum(got, 1)
        fakes = np.bincount(lab[n0:], minlength=k)
        alarm = (got > 0) & (inside > 0.9)
        fake = fakes > size / 2
        line = f"resolution {res:2d}, {IN} links inside + {out:2d} out, cells of {cell:2d}, seed {seed}: fakes alarmed {fakes[fake & alarm].sum():2d} of {RING} | real groups alarmed, by size:"
        for lo, hi in ((2, 4), (5, 9), (10, 29), (30, 120)):
            q = (size >= lo) & (size <= hi) & ~fake & (got > 0)
            line += f"  {lo}-{hi}: {(q & alarm).sum()} of {q.sum()}"
        print(line, flush=True)
