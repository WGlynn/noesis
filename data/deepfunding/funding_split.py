#!/usr/bin/env python3
"""Split the jury-value vs funding correlation in RESULTS-RICH-JUDGE.md (B) into its two parts.

Added 2026-12-19 after Boardy asked for it: 76 of the 108 repos got no funding, so the all-repo rank
correlation (-0.053) mixes two questions. (1) Among the repos that were funded, does the jury's value
track how much they got? (2) Does the jury's value separate funded repos from unfunded ones?
Reuses rich_judge_backtest.py's own Bradley-Terry fit, so the all-repo number reproduces -0.053 exactly.
Deterministic (seed 0). Run: python funding_split.py
"""
import os
import sys

import numpy as np
import pandas as pd

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rich_judge_backtest as rb  # noqa: E402


def rank(x):
    return pd.Series(x).rank().to_numpy()


def resid(y, x):
    X = np.c_[np.ones_like(x), x]
    return y - X @ np.linalg.lstsq(X, y, rcond=None)[0]


def main():
    meta, _, funding, _, _ = rb.load_features()
    pairs, repos = rb.load_pairs()
    S = rb.bradley_terry_strengths(pairs, repos)
    common = [r for r in repos if r in funding]
    s = np.array([S[r] for r in common])
    f = np.array([funding[r] for r in common])
    m = f > 0
    rng = np.random.default_rng(0)
    print(f"all repos: n={len(common)}, funded={int(m.sum())}, rho={rb.spearman(s, f):+.3f}")

    sf, ff = s[m], f[m]
    rho = rb.spearman(sf, ff)
    n = int(m.sum())
    boot = [rb.spearman(sf[i], ff[i]) for i in (rng.integers(0, n, n) for _ in range(5000))]
    perm = np.array([rb.spearman(sf, rng.permutation(ff)) for _ in range(5000)])
    print(f"funded only: n={n}, rho={rho:+.3f}, bootstrap 95% [{np.nanpercentile(boot, 2.5):+.2f}, "
          f"{np.nanpercentile(boot, 97.5):+.2f}], permutation p={(np.abs(perm) >= abs(rho)).mean():.4f} (5000 shuffles)")

    st = np.array([meta[r][0] for r in np.array(common)[m]])  # log stars
    part = np.corrcoef(resid(rank(sf), rank(st)), resid(rank(ff), rank(st)))[0, 1]
    print(f"funded only, controlling for log stars: partial rho={part:+.3f} "
          f"(stars~funding {rb.spearman(st, ff):+.3f}, jury~stars {rb.spearman(sf, st):+.3f})")

    b, a = np.polyfit(sf, np.log(ff), 1)
    r2 = np.corrcoef(sf, np.log(ff))[0, 1] ** 2
    print(f"funded only: log(usd) = {a:.2f} + {b:.2f} * jury strength, R^2={r2:.2f} "
          f"(one jury log-odds unit ~ x{np.exp(b):.1f} money)")

    a_, b_ = s[m], s[~m]
    auc = ((a_[:, None] > b_[None, :]).sum() + 0.5 * (a_[:, None] == b_[None, :]).sum()) / (len(a_) * len(b_))
    lab, null = m.copy(), []
    for _ in range(5000):
        rng.shuffle(lab)
        x, y = s[lab], s[~lab]
        null.append((x[:, None] > y[None, :]).sum() / (len(x) * len(y)))
    p = (np.abs(np.array(null) - 0.5) >= abs(auc - 0.5)).mean()
    print(f"funded vs unfunded: AUC={auc:.3f} (0.5 = no separation), permutation p={p:.3f}; "
          f"median jury strength funded {np.median(a_):+.2f} vs unfunded {np.median(b_):+.2f}")


if __name__ == "__main__":
    main()
