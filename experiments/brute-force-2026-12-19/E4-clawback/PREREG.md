# E4 pre-registration: does vesting plus clawback make honest beat fake? (written 2026-12-19 ~15:30 CT, before any result)

## Question
A contribution is paid per unit of claimed use. Some claimed use is faked (a ring buys it at cost c_fake per unit).
Vesting holds part of the payout back so it can be clawed back if the use is exposed as fake; a bond is a separate
deposit forfeited on exposure. Which designs deter faking while a poor honest contributor, who discounts delayed
money heavily, still finds it worth taking part? Nature sweep N8 (same day) suggests splitting the provisional
payout (short) from the penalty (long, separate trace); this tests that.

## Model (all values fixed here; deterministic grid, no randomness)
- Payout 1 per unit of claimed use. Fraction a is paid at once; the rest (1 - a) is paid at epoch W if the unit
  has not been exposed by then. A bond B per unit is posted at epoch 0 and returned at epoch W_B if not exposed
  by then; on exposure the unvested payout and the bond are forfeited.
- A faked unit is exposed with probability h per epoch. An honest unit is wrongly exposed with probability e per
  epoch (false positives), e in {0, 0.01}.
- Per-epoch discount d: honest poor d = 0.05, honest rich d = 0.005, the ring (capital-rich) d = 0.005.
- Fake profit per unit:   a + (1-a)(1-d_f)^W (1-h)^W + B (1-d_f)^W_B (1-h)^W_B - B - c_fake
- Honest profit per unit: a + (1-a)(1-d)^W (1-e)^W + B (1-d)^W_B (1-e)^W_B - B - c_real, with c_real = 0.5
- A design (a, W, B, W_B) WORKS for a cell (h, c_fake, e) if fake profit <= 0 AND honest-poor profit > 0.
- Grid: a in {0, .25, .5, .75, .9, 1}; W in {0, 1, 2, 5, 10, 20, 50, 100}; B in {0, .25, .5, 1, 2};
  W_B in {10, 50, 200} (W_B ignored when B = 0). Cells: h in {0, .001, .005, .02, .1, .5};
  c_fake in {0, .1, .25, .5, .75, .9}.
- Strategy mapping (assumptions, not measurements): dense ring with citation loops h = 0.5 (loops are caught);
  star hub h = 0.1; laundering through intermediaries h = 0.02; acyclic wash h in {0, 0.001, 0.005} (0% in-graph
  separation; exposure only from outside evidence).
- Single-trace = designs with B = 0. Two-trace = designs with B > 0 (a short or immediate payout, a long bond).

## Predictions
- H1 (poor-honest patience). With B = 0 and e = 0, no design works at h = 0.005, c_fake = 0.25: deterring the fake
  needs a window so long that the poor honest contributor loses money.
- H2 (two traces beat one). With e = 0, the set of working cells is strictly larger with bonds allowed than with
  B = 0 only.
- H3 (time is worth only the detection it rides on). At h = 0, allowing vesting and bonds never enlarges the working
  region relative to paying everything at once (a = 1, W = 0, B = 0).
- H4. At h = 0.5 (dense ring), some design works for every c_fake, including 0.
- H5. Raising e from 0 to 0.01 shrinks the working region with bonds by more cells than without bonds.

## What would change the conclusion
If H1 fails, the poor-honest failure is overstated and a single window suffices. If H2 fails, the N8 two-trace
transfer adds nothing here. If H3 fails, the model has a bug (with no detection, delay can only hurt the patient
side less than the impatient one).

## Honest floor
A toy model. The exposure rates h are assumptions mapped to attack shapes, not measured; the cost c_fake is the
open problem P1 itself, here a free parameter. The result maps where the boundary lies under these assumptions.
