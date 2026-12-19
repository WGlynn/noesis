# E3 results: what judges should report, and how to weight them (2026-12-19 ~16:00 CT)

> **Same-day review (REVIEW-round2.md) supersedes the headline here:** the quoted numbers are post-hoc; agreement weighting suppressed the selective ring best (ring weight 0.013), a trade-off this file did not report.

PREREG.md sha256: 41c2b9ea371089277afde677bac4545d99883238d95826a0101d9b82958d6c92 (prereg.sha256). Script:
e3_sim.py (10 seeds, rounds 21-40 scored). Raw: results_raw.txt. Post-hoc, labeled, not pre-registered:
results_posthoc_eta.txt (same model at eta 20 and 50).

## Honest floor first
A toy model: judges are noise models, the ring is one simple strategy, and outcomes are assumed for 20% of items
with modest noise, which is the hard part in practice. At the pre-registered weighting (eta 5) the weights barely
moved (every arm stayed near equal weights), so the pre-registered verdicts are mostly about a weak selector;
the sharper post-hoc runs carry the reading and are labeled as such.

## Verdicts (pre-registered, eta 5)
- **H1 (price calibration worse than rank): SUPPORTED in sign, negligible in size** (Spearman 0.954 vs 0.958
  predictable audits; 0.957 vs 0.959 random).
- **H2 (agreement weighting rewards the correlated bloc): SUPPORTED.** Bloc weight 0.38 vs headcount 0.30.
- **H3 (bloc below headcount under rank or coarse calibration): MIXED.** Yes with predictable audits (0.288,
  0.290); no with random audits (0.317, 0.315).
- **H4 (ring keeps >= 0.20 and inflates > 10 points with predictable audits; < 0.10 with random): FAILED.** The
  ring held about its headcount (0.195 to 0.203) and inflated its items by about 10 points with predictable
  audits; random audits cut inflation to about 6 points but its weight stayed near 0.16.
- **H5 (coarse within 0.02 of rank): SUPPORTED** (0.959 vs 0.958).

## Post-hoc (labeled): sharper weighting, eta 20 and 50
- **Agreement weighting hands control to the correlated bloc and costs accuracy:** bloc weight 0.91 to 1.00,
  Spearman falls from about 0.96 to 0.87-0.88. This is P4 in numbers: correlated judges agree for free, and
  rewarding agreement rewards the correlation.
- **Unpredictable audits neutralize the selective ring; predictable ones do not.** With random audits and
  outcome weighting the ring's weight falls to 0.02-0.10 and its inflation to 0-4 points; with predictable audits
  it keeps 0.14-0.22 and inflates 6-11 points.
- **Judge by order, not by price.** Rank calibration gives the best accuracy at every sharpness (0.960-0.965);
  price calibration trails (0.949-0.956) and, with predictable audits at eta 50, leaves the ring its full share
  (0.219), because it punishes honest judges for their rate convention.
- **Coarse verdicts are fine at moderate sharpness (eta 20, within 0.003 of rank) and degrade when weighting is
  very sharp** (eta 50: 0.937-0.943), because a coarse loss is noisy and sharp weighting then selects on noise.

## Reading
Three design rules, each consistent with the nature sweep and E2: (1) calibrate judges on order, not on price;
the rate is a convention to rescale, the order is the measurement (N7). (2) Never weight judges by agreement with
each other; it selects correlation, not accuracy. (3) Audits must be unpredictable to the judged; a selective
strategy survives any calibration on a set it can foresee. Weighting sharpness is a real parameter: too gentle
selects nothing, too sharp on a coarse signal selects noise.
