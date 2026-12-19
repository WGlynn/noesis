# E11 results: tests drawn after the contribution is fixed (2026-12-19 ~16:40 CT)

> **Same-day review (REVIEW-round2.md) supersedes the headline here:** the commit step was not tested (the commitment hashed a name, the beacon was a counter); H3 is a sample estimating its own distribution; the chain relabels P1 rather than narrowing it.

PREREG.md sha256: 5a11fc6b16719293c0010e28ed7cdf0e6198f0ae1f16b88802cabaeb0f7fe19c. Script: e11_seeded.py.
Raw: results_raw.txt.

## Honest floor first
Mostly by construction, as the pre-registration said. The spec is a stand-in (4-byte shingle Jaccard), not a Noesis
module; the four contributions are hand-written strategies; REAL-USE is an assumed distribution; the beacon is
simulated deterministically (sha256 of a counter) for reproducibility, which is fine here because no contribution
sees it. What this adds is a working commit, beacon, draw, score pipeline and an explicit poisoning bound.

## Verdicts
| contribution | FIXED (published 30) | SEEDED, generator G1 | SEEDED, real-use traces G2 | REAL use |
|---|---|---|---|---|
| REAL | 1.000 | 1.000 | 1.000 | 1.000 |
| KEYED (answer key) | 1.000 | 0.000 | 0.000 | 0.000 |
| GEN-SPECIAL (fits the generator's support) | 1.000 | 1.000 | 0.690 | 0.693 |
| PARTIAL (drops short inputs) | 1.000 | 0.996 | 0.944 | 0.932 |

- **H1 SUPPORTED.** Drawing tests after the commit takes an answer key from 1.0 to 0.0.
- **H2 SUPPORTED.** A contribution fitted to the generator's support passes 100% of the generator's tests while it is
  only 69% useful on real inputs. A generator unlike real use can be gamed.
- **H3 SUPPORTED.** Drawing from real-use traces puts every contribution's test score within 0.012 of its real score.
- **H4 SUPPORTED.** A ring controlling share q of the traces raises its score by about q times (1 - its real score):
  +0.026, +0.088, +0.162 at q = 0.1, 0.3, 0.5 (predicted +0.031, +0.092, +0.154).

## Reading, and where it stops
Committing first and drawing tests afterwards removes answer keys entirely, and drawing the tests from real-use
traces makes the test measure usefulness on real inputs. What a ring can still do is poison the traces, and that buys
a bounded, linear tilt: it can choose which inputs get tested, not pass tests its code fails. Under these
assumptions, P1 changes shape for the capability layer, from unbounded fake usage to a distribution tilt of at most
q times the missing usefulness.

Where it stops: passing tests on real inputs proves a contribution does what it claims, not that anyone wants it. A
ring can write correct but useless code and fake the traces that call it (q = 1 for its own niche). Demand, the
"is it wanted" half of worth, still needs independent use. So the measurement chain now ends in one question: whose
needs set the task distribution. That is P2 (who decides), reached from P1. It is a narrower question than either
was this morning, not an answer to it.
