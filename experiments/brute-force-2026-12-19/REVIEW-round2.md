# Devil's-advocate review of round 2 (E3, E4, E6-E9, E11, E12), 2026-12-19 ~16:35 CT

A separate subagent argued against the chain; it re-ran E3, E4 and E11 and recomputed E8. The key code claims below
were re-checked by hand. Verdict: **round 2 re-expressed P1; it did not narrow it.** Corrections below supersede the
headline lines in QUEUE.md and the RESULTS files, which now point here.

## Corrections (verified)
1. **E11/E12 relabel P1.** The testable half (capability: does the code do what it claims) was never P1. The other
   half (demand, independent use) reappears as "are the task sources independent", which is P1 one level up. E11's
   H3 (score within 0.012 of real use) is a sample estimating its own distribution, about one standard error.
   Correct statement: P1 split into capability (testable) and independence of demand (unchanged, now asked of
   task sources).
2. **Already known.** The October trilemma (docs/research/resolving-worth-blindness-exogenous-anchors.md, lines
   50-54: worth is taxed in time, capital or authority, and Noesis refuses authority) already covers E6's two
   anchors; "hand it to the task source" moves into the authority column the project refused. Commit-then-draw
   random challenges is the spot-check design of proofs of retrievability (Juels and Kaliski, CCS 2007); safe reuse
   of held-out data is Dwork et al. (Science 2015); E8 is benchmark contamination.
3. **E12's cap is dilution, not a bound, and it is not the finality floor.** The floor (runtime.rs:1864) is a
   conjunction: each dimension has a veto. A capped mixture is an average with no veto. A funded ring can hold
   three of the four sources (burn the fee, fake the traces, earn standing): Q = 0.75 shows a 70%-useful
   contribution as 92.5%. A captor can also sabotage a rival by Q times its usefulness. Pairwise-bounded quadratic
   funding (Buterin 2019) is the closer prior art.
4. **E7 contradicts E12.** Paid demand steers which tests run, tests decide credit, credit becomes standing: money
   buys voice indirectly. If kept, paid-demand draws must stay out of any score that writes standing.
5. **E4's "about 1.8x" is a grid artifact** (0.9 / 0.5, the next grid point). Re-run on a fine grid the threshold is
   about 1.56-1.68x at the post-hoc 0.2 margin and lower at the pre-registered margin of 0; it moves with the
   ring's discount rate. The general statement is an identity: without detection, deterrence needs c_fake above
   c_real plus the honest margin. E4's pre-registration said an H3 failure would indicate a bug; RESULTS called
   it the finding.
6. **E8's "10 to 100 times" holds only at a key-to-skill cost ratio of 0.1** (at 0.01 and S = 30, faking is cheaper,
   R = 0.81). "Knowledge is generative" is built into the cartoon, not found by it; real code has cheap keys
   (test-overfitting patches, Smith et al., FSE 2015). E10, which would relax this, was not run.
7. **E11's commit step was not tested.** The commitment hashed the strategy's name, not its code, and the beacon was
   a deterministic counter with no adversary grinding it. Correct statement: fresh draws defeat answer keys; commit
   ordering untested.
8. **E3's quoted numbers are post-hoc** (eta 20/50) and the queue line dropped the label. Not reported: agreement
   weighting suppressed the selective ring best (ring weight 0.013). A ring lying 30% of the time kept more weight.

## What survives
Modest and mostly known: fresh random draws defeat answer keys; deterrence without detection needs c_fake above
c_real plus the honest margin; weighting judges by agreement rewards correlated blocs; a mixture's tilt is linear in
captured share. P1 is open as it was this morning, and the October conjunctive-anchor design stands stronger than
E12. Status labels for ledger rows 7, 8 and 9 are lowered to match.

## Lesson for the process
Round 2 ran fast, one pass per item, and the headlines outran the data. The pre-registrations were honest; the
summaries rounded up. The devil's advocate caught it before anything shipped, which is the pipeline doing its job.
