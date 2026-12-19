# Brute-force research queue, 2026-12-19 (single-threaded)

Run one at a time; pre-register each (PREREG.md before any result, sha256 in RESULTS.md).

- E1 DONE (7a9f7bbd): varied junk keeps its submission deposit (refund keys on novelty); pinned as
  node/tests/submission_deposit.rs::varied_junk_is_refunded_today_open_gap; SECURITY.md overclaims corrected.
- E2 the peg: a ring overpays its own work to pump the money-per-standing rate (its real cost is only
  frictions, since it pays itself). Compare rate estimators (mean, median, trimmed, per-payer cap, an imperfect
  payer-independence flag q, cost-floor/ceiling clamp) incl. Sybil payer identities; find the boundary where
  manipulation stops paying. Noise calibrated from data/deepfunding (E2-peg/calibrate_sigma.py).
- E3 DONE (E3-judges/RESULTS.md): calibrate on order not price; never weight by agreement (bloc takes
  0.91-1.00 in a POST-HOC sharp run); audits must be unpredictable (selective ring falls to 0.02-0.10 weight).
  Original entry: judge selection: price vs coarse-verdict vs ranking calibration, with deliberately correlated judges and the
  selective ring from docs/research/calibrated-judges-2026-11-18.md.
- E4 DONE (E4-clawback/RESULTS.md): vesting and bonds are worth only the detection they ride on plus an existing
  cost gap; for acyclic wash, deterrence with a fair honest margin needs c_fake above c_real plus the honest margin (the '1.8x' was a grid artifact, see REVIEW-round2.md); two traces beat one.
  Original entry: honest beats dishonest: vest + clawback on later independent use vs star / acyclic wash / dense ring /
  laundering, with c_fake (cost to fake one unit of independent use) explicit; the poor-honest-patience failure.
- N8, N9 DONE (etm 803c2d5): delayed credit splits provisional from settled; thin first prints are unreliable.
- N1 nature sweep (ETM ledger method, predictions before search): costly signalling (handicap vs index, differential
  vs flat cost; is PoW costly signalling?), neural credit assignment and value range adaptation, honeybee quorum,
  immune two-signal and danger model, greenbeards, thin-market price discovery. Not covered by ETM X5-X11.

## Round 2 (2026-12-19 ~16:30, aimed at P1)
- E6 DONE (E6-anchors/ANALYSIS.md, derivation): every signal that holds bottoms out in money that leaves the ring
  or a measured property on unforeseeable tasks.
- E7 DONE (analytic, in E6): burned money anchors pay (ring loses 1 - y per unit) but must never write standing.
- E8 DONE (E8-index/RESULTS.md): fresh tasks make faking 10-100x real work ONLY at key/skill cost 0.1 (cartoon; see REVIEW); any leaked task
  pool caps the fake's cost at P/2 keys. The index route needs a task generator nobody can enumerate.
- E9 DONE (E9-task-source/NOTE.md, literature + design idea): AI evals already ran E8 (contamination);
  synthesis: open generator, contribution committed first, tasks drawn with randomness revealed after the commit.
- NEXT candidates: E9 (done above) what an unenumerable task generator looks like for code (fuzzing, property tests, held-out
  downstream builds); E10 partial knowledge and generalizing keys (relax the E8 cartoon).
- E11 DONE (E11-seeded-tests/RESULTS.md, pre-registered, 4/4 held, mostly by construction): commit then draw
  removes answer keys (1.0 -> 0.0); real-use traces align test score with usefulness (within 0.012); poisoning a
  share q of traces buys about q*(1 - usefulness). Demand ('is it wanted') still reduces to P2: whose needs set
  the task distribution.
- E12 DONE (E12-task-mixture/ANALYSIS.md, derivation): P2 candidate = capped mixture of independent task sources
  (paid demand, downstream traces, spec draws, standing-weighted requests); capturing sources of total share Q tilts
  scores by at most Q*(1 - usefulness). Open: collusion across all sources; who sets the caps. Design choice is Will's.

## Round 2 review (REVIEW-round2.md): round 2 re-expressed P1, it did not narrow it. Capability is testable (never
  P1); independence of demand reappears as independence of task sources. Prior art: October trilemma, PoR spot
  checks, reusable holdout, contamination. E12's mixture is weaker than the October conjunctive anchors. P1 open.
- E13 DONE (E13-layers/NOTE.md, arithmetic on October's open test 2, skeptic-checked): across layers priced costs
  mostly add (per identity; locked capital over time multiplies), independent detectors that destroy a sunk cost
  multiply, shared assets and correlated blind spots collapse. ARCHITECTURE.md:585 wording softened accordingly.
