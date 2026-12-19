# E4 results: vesting, clawback and bonds against faked use (2026-12-19 ~15:40 CT)

> **Same-day review (REVIEW-round2.md) supersedes the headline here:** the 1.8x figure is a grid artifact; the general statement is c_fake above c_real plus the honest margin, with the multiple depending on margin and discount.

PREREG.md sha256: 9041bd003f810b72d3e61b3966841ad9d95960f1d443a8cc567baf5b0510b4c0 (prereg.sha256). Script:
e4_sim.py (deterministic grid). Raw output: results_raw.txt. Post-hoc check (not pre-registered, labeled):
e4_margin_posthoc.py, results_posthoc.txt.

## Honest floor first
A toy model on a grid. Exposure rates h are assumptions mapped to attack shapes, not measurements. The cost to
fake, c_fake, is open problem P1 itself and enters as a free parameter. Nothing here is a property of the built
node; it maps where the boundary lies under these assumptions.

## Verdicts
- **H1 (poor-honest patience): SUPPORTED.** At h = 0.005 (acyclic wash), c_fake = 0.25, no single-window design
  deters the fake while the poor honest contributor still profits.
- **H2 (two traces beat one): SUPPORTED.** Working cells 18 with bonds vs 14 without (e = 0). The added cells are
  where detection exists (star h = 0.1 at c_fake 0.25; dense ring h = 0.5 at c_fake 0) plus h <= 0.001 at
  c_fake 0.75. The designs found have the N8 shape: payout within 0 to 5 epochs, bond held 10 to 200 epochs.
- **H3 (time is worth only the detection it rides on): FAILED as worded, and the failure is the finding.** At
  h = 0, delay and bonds do enlarge the region (c_fake 0.75 and 0.9 become deterred; pay-at-once deters nothing).
  They do it as fees: a long-locked bond or a deep discount burns value from everyone, and when faking costs more
  than honest work (c_fake > c_real = 0.5) a fee can sit between the two. Every working cell at h = 0 has
  c_fake > c_real. So without detection, time and bonds cannot create deterrence; they can only convert an
  existing cost gap into it. The prediction missed that conversion.
- **H4 (dense ring deterred at any cost): SUPPORTED with bonds** (all c_fake at h = 0.5); single-window designs
  miss c_fake = 0.
- **H5 (false positives hurt bond designs more): FAILED.** At e = 0.01 per epoch neither region shrank; the working
  bond designs use short enough holds that a 1% false-exposure rate costs little.

## Post-hoc (labeled): require the poor honest contributor to keep a real margin
Many working designs leave the honest contributor near zero profit. Requiring margin > 0.2: 14 cells with bonds,
10 without. For the open-problem attack (acyclic wash, h <= 0.005), only c_fake = 0.9 stays deterred, that is,
only when faking one unit of use costs about 1.8 times the honest cost of producing it (and 90% of the payout).

## Reading
Vesting and clawback are worth exactly the detection they ride on, plus whatever cost gap already exists between
faking and doing the work. For the attack that matters most (a ring with novel content and no loops, 0% in-graph
separation) there is little detection to ride on, so the design leans entirely on c_fake > c_real: independence
that costs money to fake. This is P1 again, now with a number attached in this toy model: deterrence with a fair
margin for poor honest contributors needs faking to cost roughly 1.8 times honest work. Two traces (fast payout,
long bond) are the better shape wherever detection exists, matching N8, and they spare the poor honest
contributor the long wait that a single window imposes.
