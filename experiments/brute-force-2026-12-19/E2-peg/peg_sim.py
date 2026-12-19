#!/usr/bin/env python3
"""E2: can a ring pump the peg? Implements PREREG.md exactly (seed 0, 400 reps per cell). Run: python -B peg_sim.py"""
import numpy as np

REPS, SEED = 400, 0
NH = [5, 20, 100]
SIGMAS = [0.41, 0.82]
MS = [1.5, 2, 4, 10, 100]
FS = [0.01, 0.05]
CIDS = [0, 0.1, 1, 10]
ESTS = ["MEAN", "MEDIAN", "TRIM20", "FLAG50", "FLAG90"]
Q = {"FLAG50": 0.5, "FLAG90": 0.9}


def trim20(a):
    a = np.sort(a, axis=1)
    n = a.shape[1]
    g = int(0.2 * n)
    return a[:, g:n - g].mean(axis=1) if n - 2 * g > 0 else a.mean(axis=1)


def est(name, honest, ring_rows):
    """honest: (REPS, nh); ring_rows: list of per-rep arrays of counted ring rates."""
    out = np.empty(REPS)
    for i in range(REPS):
        x = np.concatenate([honest[i], ring_rows[i]])
        if name == "MEAN":
            out[i] = x.mean()
        elif name == "TRIM20":
            out[i] = trim20(x[None, :])[0]
        else:
            out[i] = np.median(x)
    return out


def k_grid(nh):
    return sorted({1, 2, max(1, nh // 4), max(1, nh // 2), nh, 2 * nh, 3 * nh})


def shifts():
    """Expected rate shift and expected flagged fraction per (est, nh, sigma, k, m)."""
    rng = np.random.default_rng(SEED)
    res = {}
    for nh in NH:
        for sg in SIGMAS:
            honest = np.exp(sg * rng.standard_normal((REPS, nh)))
            base = {e: est(e if e in ("MEAN", "TRIM20") else "MEDIAN", honest, [np.array([])] * REPS) for e in ESTS}
            for k in k_grid(nh):
                keep = {e: (rng.random((REPS, k)) >= Q.get(e, 0.0)) for e in ESTS}
                for m in MS:
                    for e in ESTS:
                        rows = [np.full(int(keep[e][i].sum()), float(m)) for i in range(REPS)]
                        with_ring = est(e if e in ("MEAN", "TRIM20") else "MEDIAN", honest, rows)
                        res[(e, nh, sg, k, m)] = (float((with_ring - base[e]).mean()), Q.get(e, 0.0))
    return res


def l_star(res, e, nh, sg, f, cid):
    """Smallest leverage L (= S_ring / nh) at which the ring's best (k, m) profit is > 0.
    profit = shift * L * nh - k * (cid + (1-q) * f * m + q * m); for each (k, m) with shift > 0 the break-even
    L is cost / (shift * nh); L* is the minimum over (k, m)."""
    best = np.inf
    for k in k_grid(nh):
        for m in MS:
            sh, q = res[(e, nh, sg, k, m)]
            if sh <= 0:
                continue
            cost = k * (cid + (1 - q) * f * m + q * m)
            best = min(best, cost / (sh * nh))
    return best


def first_conversion():
    rng = np.random.default_rng(SEED + 1)
    rows = []
    for out in (20.0, 0.05):
        for n in (5, 10, 20, 50):
            x = np.exp(0.82 * rng.standard_normal((REPS, n)))
            x[:, 0] = out
            rows.append((out, n, float(np.abs(x.mean(axis=1) - 1).mean()), float(np.abs(np.median(x, axis=1) - 1).mean())))
    return rows


def main():
    res = shifts()
    print("L* = leverage (ring standing paid at the peg per honest conversion) above which pumping pays")
    print(f"{'est':7s} {'N_h':>4s} {'sigma':>5s} {'f':>5s} " + " ".join(f"cid={c:<5g}" for c in CIDS))
    for e in ESTS:
        for nh in NH:
            for sg in SIGMAS:
                for f in FS:
                    vals = [l_star(res, e, nh, sg, f, c) for c in CIDS]
                    print(f"{e:7s} {nh:4d} {sg:5.2f} {f:5.2f} " + " ".join(f"{v:9.3g}" for v in vals))
    print("\nmax shift any ring can buy (k up to 3*N_h, m up to 100), sigma 0.82:")
    for e in ESTS:
        print(" ", e, {nh: round(max(res[(e, nh, 0.82, k, m)][0] for k in k_grid(nh) for m in MS), 3) for nh in NH})
    print("\nfirst conversion is an outlier; mean |r_hat - 1| (sigma 0.82):  outlier  n  MEAN  MEDIAN")
    for out, n, me, md in first_conversion():
        print(f"  x{out:<5g} n={n:<3d} {me:.3f} {md:.3f}")


if __name__ == "__main__":
    main()
