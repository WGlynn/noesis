# E11 pre-registration: tests drawn after the contribution is fixed (written 2026-12-19 ~16:30 CT, before any result)

## Question
E9's design: publish the task generator, fix the contribution first (a hash commitment), then draw the tests with
randomness revealed after the commit. Prototype the pipeline and measure three things: does it defeat a contribution
keyed to a known test set; can a contribution game the generator itself by fitting its support instead of the real
problem; and if the generator draws from real-use traces, how much does a ring gain by poisoning a share q of them?

## Model (all values fixed here)
- Spec (a stand-in, not a Noesis module): sim(a, b) = Jaccard similarity of the sets of 4-byte shingles of two byte
  strings (1.0 if both have no shingles). A test case passes if the output is within 1e-9 of the reference.
- Contributions: REAL (correct); KEYED (a lookup table for the 30 published tests, returns 0.5 otherwise);
  GEN-SPECIAL (correct when both inputs are at most 64 bytes, returns 0 otherwise); PARTIAL (correct except it
  returns 0.0 when either input is shorter than 4 bytes).
- Distributions: GEN (lengths uniform 0..64, bytes from a 4-letter alphabet with probability 0.5, else 0..255);
  REAL-USE (lengths log-uniform 1..4096 with 10% empty or short inputs under 4 bytes, same byte rule).
  Pairs share a common prefix with probability 0.5 so similarities are not all near zero.
- Regimes: FIXED = the 30 published tests (drawn once from GEN, seed 0); SEEDED = 300 tests drawn from the stated
  distribution with seed = sha256(beacon || commitment), where the beacon is 32 random bytes revealed after the
  commitment; REAL = 2000 tests from REAL-USE (the ground truth of usefulness).
- Generator variants: G1 = GEN; G2 = REAL-USE; G3(q) = a mixture where a ring controls share q of the traces and
  fills them with pairs of at most 64 bytes, q in {0, 0.1, 0.3, 0.5}.
- 20 beacons per cell; report mean pass rates.

## Predictions
- H1. KEYED passes 1.0 on FIXED and < 0.1 on SEEDED under G1 and G2.
- H2. GEN-SPECIAL passes >= 0.95 on SEEDED(G1) and <= 0.8 on REAL: a generator whose support differs from real use
  can be gamed.
- H3. Under G2 every contribution's SEEDED score is within 0.05 of its REAL score.
- H4. Under G3(q), GEN-SPECIAL's SEEDED score exceeds its REAL score by about q times (1 - its REAL score), so
  poisoning gains at most linearly in q.

## Honest floor
Mostly by construction; the value is a working pipeline and an explicit poisoning bound, not a discovery. The spec
is a stand-in, the contributions are hand-written strategies, and REAL-USE is an assumed distribution. Where real-use
traces come from without being faked is P1 again; H4 only bounds what a poisoned share can buy.
