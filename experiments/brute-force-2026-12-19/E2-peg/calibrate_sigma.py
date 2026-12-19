#!/usr/bin/env python3
"""E2-peg calibration input (run BEFORE PREREG.md is written; it is an input, not a result).

Reads the Deep Funding data through data/deepfunding/rich_judge_backtest.py (read-only import, no
bytecode written) and reports the dispersion of log(usd) around the jury-strength fit among the 32
funded repos (the fit in RESULTS-RICH-JUDGE.md "(B) split": slope 0.84, R^2 0.40).

The residual SD is used as one value of sigma, the lognormal noise of an honest conversion's
observed rate (money per unit of standing) around the true rate r*.
Run: python -B calibrate_sigma.py
"""
import os
import sys

import numpy as np

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
DF = os.path.normpath(os.path.join(HERE, "..", "..", "..", "data", "deepfunding"))
sys.path.insert(0, DF)
import rich_judge_backtest as rb  # noqa: E402


def main():
    _, _, funding, _, _ = rb.load_features()
    pairs, repos = rb.load_pairs()
    S = rb.bradley_terry_strengths(pairs, repos)
    common = [r for r in repos if r in funding]
    s = np.array([S[r] for r in common])
    f = np.array([funding[r] for r in common])
    m = f > 0
    x, y = s[m], np.log(f[m])
    b, a = np.polyfit(x, y, 1)
    res = y - (a + b * x)
    n = len(y)
    r2 = np.corrcoef(x, y)[0, 1] ** 2
    sd_y = y.std(ddof=1)
    sd_res = np.sqrt((res ** 2).sum() / (n - 2))
    # residual SD if the slope were forced to 1 (pay strictly proportional to exp(value))
    res1 = y - x - (y - x).mean()
    sd_res1 = res1.std(ddof=1)
    print(f"funded n={n}  fit log(usd) = {a:.2f} + {b:.2f} x   R^2={r2:.3f}")
    print(f"SD(log usd) = {sd_y:.3f}   residual SD (fitted slope, ddof 2) = {sd_res:.3f}")
    print(f"residual SD if slope forced to 1 = {sd_res1:.3f}")
    print(f"check: SD(log usd)*sqrt(1-R^2) = {sd_y * np.sqrt(1 - r2):.3f}")


if __name__ == "__main__":
    main()
