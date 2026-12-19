# E2 pre-registration: can a ring pump the peg? (written 2026-12-19 ~11:35 CT, before any result)

## Question
The peg is a rate r (money per unit of standing) estimated from conversions: outside payments for work, each
read against the standing that work earned. The estimate pays unsold standing U at r per epoch (the judged
portion; design from the 2026-12-19 exchange with Boardy). A ring that owns share s of U can overpay for its OWN
work to pump r. Because it pays itself, its real cost per conversion is frictions, not the headline price.
Which estimators bound this, and where is the boundary at which manipulation stops paying?

## Model (all values fixed here)
- True rate r* = 1. Honest conversions: N_h in {5, 20, 100}, each observed rate x = exp(sigma * e), e ~ N(0,1).
  sigma in {0.41, 0.82}; 0.82 is the Deep Funding residual SD (calibrate_sigma_output.txt), 0.41 is half of it.
- Ring: k conversions through k payer identities (k on a grid up to 3*N_h), each at rate m (m in {1.5, 2, 4,
  10, 100}), each buying w = 1 unit of the ring's own work. Cost per conversion: c_id + f*m*w, where c_id in
  {0, 0.1, 1, 10} is the cost of one payer identity and f in {0.01, 0.05} the friction on recycled money.
- Estimators: MEAN; MEDIAN; TRIM20 (20% trimmed mean); FLAG50 and FLAG90 = MEDIAN after an imperfect
  payer-independence check drops each ring conversion with probability q = 0.5 / 0.9; a dropped (flagged)
  conversion's payment is burned, so it costs c_id + m*w instead of c_id + f*m*w.
- Gain = E[r_hat(with ring) - r_hat(honest only)] * S_ring, where S_ring = s*U. Leverage L = S_ring / N_h
  (ring standing paid at the peg per honest conversion). Monte Carlo, 400 reps per cell, seed 0.
- The ring best-responds: for each (estimator, N_h, sigma, f, c_id) it picks k and m to maximize profit.
  L* = the smallest leverage at which its best profit is > 0.
- First-conversion check: honest only; the first conversion is an outlier (x20 or x0.05); report |r_hat - 1|
  after n = 5, 10, 20, 50 conversions for MEAN and MEDIAN.

## Predictions
- H1. MEAN is pumpable at almost any leverage: L*(MEAN) < 1 for f = 0.01, c_id = 0, both sigmas.
- H2. MEDIAN and TRIM20 bound the shift per ring conversion regardless of m, but L* is finite under every
  estimator without a check: L*(MEDIAN, sigma 0.82, f 0.01, c_id 0, N_h 20) < 10.
- H3. FLAG90 raises L* by more than 10x over MEDIAN at the same settings.
- H4. For MEDIAN, L* rises roughly in proportion to c_id (identity cost is the main lever without a check).
- H5. First conversion: after n = 10, MEDIAN's error from a x20 first outlier is < 5%; MEAN's is > 20%.

## What would change the conclusion
If L* under MEDIAN is very large (> 1000) at realistic settings, the leverage worry is overstated and estimator
choice alone suffices. If FLAG90 does not raise L* much, an independence check does not help the peg.
