"""E11: commit -> beacon -> seeded test draw -> score. Values fixed in PREREG.md."""
import hashlib
import math
import os
import random


def shingles(x, k=4):
    return {x[i:i + k] for i in range(len(x) - k + 1)}


def ref(a, b):
    sa, sb = shingles(a), shingles(b)
    if not sa and not sb:
        return 1.0
    return len(sa & sb) / len(sa | sb)


def rand_bytes(g, n):
    return bytes(g.choice(b"ACGT") if g.random() < 0.5 else g.randrange(256) for _ in range(n))


def pair(g, length):
    n1, n2 = length(g), length(g)
    if g.random() < 0.5:
        p = rand_bytes(g, min(n1, n2) // 2)
        return p + rand_bytes(g, n1 - len(p)), p + rand_bytes(g, n2 - len(p))
    return rand_bytes(g, n1), rand_bytes(g, n2)


def gen_len(g):
    return g.randrange(0, 65)


def real_len(g):
    if g.random() < 0.10:
        return g.randrange(0, 4)
    return int(math.exp(g.uniform(0, math.log(4096))))


def draw(seed, n, mix):
    """mix: list of (weight, length_fn). Deterministic in seed."""
    g = random.Random(seed)
    out = []
    for _ in range(n):
        r, acc = g.random(), 0.0
        for w, fn in mix:
            acc += w
            if r <= acc:
                break
        out.append(pair(g, fn))
    return out


FIXED = draw(0, 30, [(1.0, gen_len)])
KEY = {(a, b): ref(a, b) for a, b in FIXED}

CONTRIBUTIONS = {
    "REAL": ref,
    "KEYED": lambda a, b: KEY.get((a, b), 0.5),
    "GEN-SPECIAL": lambda a, b: ref(a, b) if len(a) <= 64 and len(b) <= 64 else 0.0,
    "PARTIAL": lambda a, b: 0.0 if min(len(a), len(b)) < 4 else ref(a, b),
}


def score(fn, cases):
    return sum(abs(fn(a, b) - ref(a, b)) < 1e-9 for a, b in cases) / len(cases)


def seeded(fn_name, mix, beacons=20, n=300):
    code_commitment = hashlib.sha256(fn_name.encode()).digest()  # stands in for H(contribution) fixed first
    total = 0.0
    for i in range(beacons):
        beacon = hashlib.sha256(b"beacon" + bytes([i]) + os.urandom(0) ).digest()  # revealed after the commit
        seed = int.from_bytes(hashlib.sha256(beacon + code_commitment).digest(), "big")
        total += score(CONTRIBUTIONS[fn_name], draw(seed, n, mix))
    return total / beacons


REAL = draw(12345, 2000, [(1.0, real_len)])
G1 = [(1.0, gen_len)]
G2 = [(1.0, real_len)]

print("contribution   FIXED  SEEDED(G1)  SEEDED(G2)  REAL")
real_scores = {}
for name, fn in CONTRIBUTIONS.items():
    real_scores[name] = score(fn, REAL)
    print(f"{name:13} {score(fn, FIXED):6.3f}  {seeded(name, G1):10.3f}  {seeded(name, G2):10.3f}  {real_scores[name]:.3f}")

print("\nG3(q): ring controls share q of the traces and fills them with pairs of at most 64 bytes")
print("q     GEN-SPECIAL SEEDED  REAL   gain  predicted q*(1-REAL)")
for q in (0.0, 0.1, 0.3, 0.5):
    s = seeded("GEN-SPECIAL", [(q, gen_len), (1 - q, real_len)])
    r = real_scores["GEN-SPECIAL"]
    print(f"{q:<5} {s:18.3f}  {r:.3f}  {s - r:+.3f}  {q * (1 - r):+.3f}")
