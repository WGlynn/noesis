"""usage: python -I single.py <posts.bin> <out.json>   (second addendum of PLAN.md)"""
import sys, re, json, random, struct, statistics as st
import numpy as np, scipy.sparse as sp
raw = open(sys.argv[1], "rb").read(); i = 0; posts = []
while i < len(raw):
    n = struct.unpack("<I", raw[i + 16:i + 20])[0]; posts.append(raw[i + 20:i + 20 + n].decode()); i += 20 + n
N = len(posts); half = N // 2; ids = {}
def p4(t, grow=False):
    d = t.encode(); s = {d[j:j + 4] for j in range(len(d) - 3)}
    if grow: return [ids.setdefault(x, len(ids)) for x in s], len(s)
    return [ids[x] for x in s if x in ids], len(s)
def matrix(rows, width):
    ind = [c for r in rows for c in r]; ptr = np.cumsum([0] + [len(r) for r in rows])
    return sp.csr_matrix((np.ones(len(ind), dtype=np.int32), ind, ptr), shape=(len(rows), width))
R = [p4(t, True)[0] for t in posts]; M = matrix(R, len(ids)); MT = M.T.tocsr()
def closest(texts, upto):
    """for each text, the largest share of its 4-byte pieces held by one single post among the first `upto[k]`"""
    q = [p4(t) for t in texts]; out = []
    for a in range(0, len(texts), 100):
        S = (matrix([r for r, _ in q[a:a + 100]], len(ids)) @ MT).tocsr()
        for k in range(S.shape[0]):
            row = S.getrow(k); keep = row.indices < upto[a + k]
            out.append((row.data[keep].max() if keep.any() else 0) / max(1, q[a + k][1]))
    return out
w5 = lambda t: (lambda w: [" ".join(w[j:j + 5]) for j in range(len(w) - 4)] or [" ".join(w)])(re.findall(r"\w+", t.lower()))
rng = random.Random(20261230)
cal = sorted(rng.sample(range(half // 5, half), 1000)); c = closest([posts[k] for k in cal], cal)
T = float(np.quantile(c, .99)); print("T from older half:", round(T, 3), "median honest closest match:", round(st.median(c), 3))
test = sorted(rng.sample(range(half, N), 600)); ct = closest([posts[k] for k in test], test)
refused = sum(x > T for x in ct) / len(ct)
# late test: 300 posts held out of the pile, same sample size as before
held = sorted(rng.sample(range(N), 300)); hs = set(held); rest = [k for k in range(N) if k not in hs]; cut = rest[len(rest) // 10]
H = [posts[k] for k in held]; hw = [w5(t) for t in H]
def near(texts, limit):  # held-out posts are not in the pile yet
    q = [p4(t) for t in texts]; mask = np.ones(N, bool); mask[held] = False; mask[limit:] = False; out = []
    for a in range(0, len(texts), 100):
        S = (matrix([r for r, _ in q[a:a + 100]], len(ids)) @ MT).tocsr()
        for k in range(S.shape[0]):
            row = S.getrow(k); d = row.data[mask[row.indices]]; out.append((d.max() if len(d) else 0) / max(1, q[a + k][1]))
    return out
seen = set(); early = None
for k in rest:
    if k == cut: early = [sum(x not in seen for x in w) for w in hw]
    seen.update(w5(posts[k]))
pay = lambda texts, share: [0 if s > T else sum(x not in seen for x in w5(t)) for t, s in zip(texts, share)]
ce, cl = near(H, cut), near(H, N)
early = [0 if s > T else e for s, e in zip(ce, early)]; late = pay(H, cl)
r = random.Random(1); src = [posts[k] for k in r.sample(rest, 600)]; pool = [w for k in rest for w in posts[k].split(" ")]
def swap(p, m):
    w = p.split(" ")
    for j in range(r.randrange(m), len(w), m): w[j] = r.choice(pool)
    return " ".join(w)
def part(p, k, m): w = p.split(" "); a = len(w) * k // m; return " ".join(w[a:len(w) * (k + 1) // m])
F = {"copy, 1 word in 10 swapped": [swap(p, 10) for p in src[:300]], "copy, 1 word in 5 swapped": [swap(p, 5) for p in src[:300]],
     "two posts stitched": [part(src[k], 0, 2) + " " + part(src[k + 300], 1, 2) for k in range(300)],
     "three stitched, 1 word in 5 swapped": [swap(" ".join(part(src[(k + 200 * z) % 600], z, 3) for z in range(3)), 5) for k in range(300)],
     "random words": [" ".join(r.choice(pool) for _ in p.split(" ")) for p in H],
     "random letters": ["".join(r.choice("abcdefghijklmnopqrstuvwxyz     ") for _ in p) for p in H]}
rate = lambda v, t: sum(v) / sum(len(x.split(" ")) for x in t); honest = rate(late, H)
out = dict(T=T, honest_refused_newer_half_pct=round(100 * refused, 2), late_total_kept=round(sum(late) / sum(early), 3),
    late_median_kept=round(st.median([a / b for a, b in zip(late, early) if b]), 3), late_zero_pct=round(100 * sum(v == 0 for v in late) / 300, 1),
    fakes_vs_honest={k: dict(pay=round(rate(pay(t, near(t, N)), t) / honest, 2), median_closest=round(st.median(near(t, N)), 3)) for k, t in F.items()})
open(sys.argv[2], "wb").write(json.dumps(out, indent=1).encode()); print(json.dumps(out, indent=1))
