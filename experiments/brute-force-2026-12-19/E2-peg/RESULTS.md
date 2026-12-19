# E2 results: can a ring pump the peg? (run 2026-12-19, after PREREG.md)

PREREG.md sha256: a74a6bddf295633a04301822de9c467787e8bce085b68fa6fc7586ada716c7d1. Script: peg_sim.py (seed 0, 400 reps per cell). Raw output: results_raw.txt.

## Honest floor first
A toy model: lognormal honest buyers, a ring that best-responds over (k payer identities, overpay multiple m),
a check that drops each ring conversion independently with probability q. Real independence checks are correlated
and gameable; real rings adapt over time. Nothing here is built in Noesis.

## Verdicts
- H1 HIT. MEAN is pumpable at almost any leverage: L* = 0.010 to 0.18 across all cells.
- H2 HIT. MEDIAN and TRIM20 L* = 0.013 to 0.30, far below 10. The median protects only while the ring's
  conversions are fewer than the honest ones; the ring pays itself, so flooding costs only frictions, and the max
  shift a ring can buy is about 99x the true rate (k up to 3*N_h, m up to 100).
- H3 HIT. FLAG90 (a 90%-accurate payer-independence check that burns a flagged payment) raises L* to 11 to 186,
  about 1000x MEDIAN, and caps the max shift at 0.37 to 0.76. FLAG50 gives L* about 1.3 to 2.1.
- H4 PARTIAL. Identity cost raises MEDIAN's L* (0.014 at c_id 0 to 0.21 at c_id 10, sigma 0.82, N_h 20, f 0.01),
  sublinearly; it is a weak lever next to the check.
- H5 MISS (MEDIAN half), and partly a design flaw: MEDIAN's error after n = 10 with a x20 first outlier is 0.32, not
  < 0.05, but the metric did not subtract the error honest noise alone gives at sigma 0.82. MEAN's is 2.26 (> 0.20,
  that half holds). Not re-scored.

## Reading
Estimator choice barely matters. What bounds the peg is (1) an independence check that burns flagged payments and
(2) leverage: how much unsold standing the peg prices per honest conversion. A thin conversion market pricing a large
pool of standing is the thin-oracle exploit shape (pump a thin market, extract from the pool it prices). Design lever,
proposed not built: cap the standing the peg prices per epoch at a multiple of independent conversion volume.
The peg therefore reduces to the capital-independence oracle, the same open item the fork, eligibility and settlement
threads reached.
