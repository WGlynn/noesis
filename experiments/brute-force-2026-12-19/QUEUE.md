# Brute-force research queue, 2026-12-19 (single-threaded)

Run one at a time; pre-register each (PREREG.md before any result, sha256 in RESULTS.md).

- E1 DONE (7a9f7bbd): varied junk keeps its submission deposit (refund keys on novelty); pinned as
  node/tests/submission_deposit.rs::varied_junk_is_refunded_today_open_gap; SECURITY.md overclaims corrected.
- E2 the peg: a ring overpays its own work to pump the money-per-standing rate (its real cost is only
  frictions, since it pays itself). Compare rate estimators (mean, median, trimmed, per-payer cap, an imperfect
  payer-independence flag q, cost-floor/ceiling clamp) incl. Sybil payer identities; find the boundary where
  manipulation stops paying. Noise calibrated from data/deepfunding (E2-peg/calibrate_sigma.py).
- E3 judge selection: price vs coarse-verdict vs ranking calibration, with deliberately correlated judges and the
  selective ring from docs/research/calibrated-judges-2026-11-18.md.
- E4 honest beats dishonest: vest + clawback on later independent use vs star / acyclic wash / dense ring /
  laundering, with c_fake (cost to fake one unit of independent use) explicit; the poor-honest-patience failure.
- N1 nature sweep (ETM ledger method, predictions before search): costly signalling (handicap vs index, differential
  vs flat cost; is PoW costly signalling?), neural credit assignment and value range adaptation, honeybee quorum,
  immune two-signal and danger model, greenbeards, thin-market price discovery. Not covered by ETM X5-X11.
