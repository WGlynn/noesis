# E3 pre-registration: what should judges report so calibration selects accuracy? (written 2026-12-19 ~15:50 CT, before any result)

## Question
Judges agree on order and disagree on magnitude (P3); correlated judges agree for free (P4). If judges are
weighted by track record against realized outcomes, which report type lets that weighting find the accurate
judges: a price (log value), a ranking, or a coarse verdict (top, middle or bottom third)? And does weighting by
agreement with the crowd (no outcomes) reward a correlated bloc? Extension of docs/research/calibrated-judges-
2026-11-18.md, which fixed the report type to a value and studied rings under track-record weights.

## Model (all values fixed here)
- Each round: 50 items, true log value z ~ N(0, 0.82) (0.82 = Deep Funding residual SD, E2 calibration).
- 20 judges. INDEPENDENT (10): report z*k_j + e, e ~ N(0, 0.5), with a fixed per-judge scale k_j = exp(N(0, 0.3))
  (each judge has its own rate convention). BLOC (6): report z*k_j + c + e', where c ~ N(0, 0.5) per item is
  SHARED by the bloc and e' ~ N(0, 0.2). RING (4): 5 of the 50 items belong to the ring; on items the ring
  believes will not be audited it reports its own items at the 95th percentile and everything else like an
  independent judge; on items it believes will be audited it reports like an independent judge.
- Audits: each round 20% of items get an outcome o = z + N(0, 0.3). PREDICTABLE: the ring knows the audited set
  in advance. RANDOM: it does not (it then treats every item as unaudited with probability 0.8, as audited with 0.2).
- Report types, all derived from the same latent report r: PRICE = r; RANK = rank of r among the 50; COARSE =
  tercile of r (1, 2, 3).
- Losses on audited items, each in [0, 1]: PRICE = min(1, mean |r - o| / 2); RANK = (1 - Spearman(r, o)) / 2;
  COARSE = share of items whose tercile differs from the outcome's tercile.
- Weights: w_j proportional to exp(-eta * L_j), eta = 5, L_j = exponentially weighted mean loss (gamma 0.9),
  40 rounds. AGREE arm: same but loss = disagreement with the current weighted consensus (no outcomes).
- Aggregate on unaudited items: weighted mean of each judge's per-round rank (rank aggregation for all types,
  so only the WEIGHTS differ between arms). Metrics over rounds 21-40, 10 seeds: Spearman(aggregate, z) on
  unaudited items; weight share of BLOC and RING; ring-item inflation = mean aggregate rank percentile of ring
  items minus their true rank percentile.

## Predictions
- H1. PRICE calibration gives a lower Spearman on unaudited items than RANK calibration (scale bias, a rate
  convention, is punished as if it were inaccuracy).
- H2. Under AGREE, the BLOC's weight share exceeds its headcount share (0.30).
- H3. Under RANK or COARSE calibration, the BLOC's weight share is below 0.30.
- H4. With PREDICTABLE audits the RING keeps at least its headcount share (0.20) of weight under every arm and
  inflates its items by more than 10 percentile points; with RANDOM audits its weight share falls below 0.10.
- H5. COARSE calibration's Spearman is within 0.02 of RANK's.

## What would change the conclusion
If H1 fails, prices calibrate fine despite rate disagreement and the order-vs-rate split is not needed for judge
selection. If H4's random-audit half fails, unpredictable audits are not enough against a selective ring.

## Honest floor
A toy model. Judges here are noise models, not minds; the ring is one simple strategy; outcomes are assumed to
exist for 20% of items with modest noise, which is the hard part in practice.
