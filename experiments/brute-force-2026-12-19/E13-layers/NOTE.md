# E13: across layers, faking costs add; only independent catches multiply (2026-12-19 ~17:15 CT)

Status: arithmetic on October's open test 2 (docs/research/layered-anchors-2026-10-16.md, "price a cheating ring
across one, two and three layers"). Not an experiment and not new: it is the attack-tree rule (an AND of steps costs
the sum of the steps; independent chances of being caught multiply). Its use is a correction to Noesis wording.

## Result (e13_layers.py; cost 1 per priced layer, catch chance 0.5 per detecting layer)
| layers | priced, separate | priced, one asset passes 2 | detecting, independent | detecting, half-correlated | detecting, fully correlated |
|---|---|---|---|---|---|
| 1 | 1 | 1 | 2 | 2 | 2 |
| 2 | 2 | 1 | 4 | 2.67 | 2 |
| 3 | 3 | 2 | 8 | 3.2 | 2 |

- **Priced layers add.** A layer the ring passes by paying (money, energy, time) adds its price. Three layers cost
  three, not one cubed or anything multiplied. A real contributor passes them for little because its independence is
  real, so they still separate honest from fake, linearly.
- **Only detection multiplies, and only if the detectors are independent.** Layers that each catch a fake with some
  chance, losing the fake's entry cost, raise the expected cost per fake that gets through by a factor per layer
  (2, 4, 8 here). With half-correlated blind spots, three layers give 3.2 instead of 8; fully correlated, one.
- **A shared asset collapses priced layers.** If one bundle (an old account with money and history) passes two
  layers, those two cost one.

## Correction (revised after the skeptic pass, same day)
October's text mixes the two kinds: it prices entries (money, energy, time) and also detects (look independent in
every layer at once; the independence gate is a detector). A real stack is priced entries with detectors on top, so
the cost per surviving fake is roughly the sum of entry prices divided by the product of the survival chances: it
adds in the numerator and multiplies in the denominator. Exceptions where priced layers multiply: capital locked for
a time layer's duration (locked K times rate times T); wall-clock waits run in parallel (closer to max than sum).
Figures are per identity; a ring of m identities pays m times as much, linear in layers. The shared-asset row is a
best case (the bundle priced at one layer); the truth lies between the larger price and the sum. Detection only
multiplies if a caught fake loses a sunk cost, and P = 0.5 is generous (at 0.05, three layers give about 1.17x).

Applied to ARCHITECTURE.md (the softened form the skeptic recommended): the faking cost multiplies only across
independent detecting layers that destroy the fake's sunk cost (and where capital is locked for a time layer's
duration); priced layers mostly add, per identity; roots bought together collapse either.
