# E6: what can anchor independence? A taxonomy by cost to fake (2026-12-19 ~16:30 CT)

> **Same-day review (REVIEW-round2.md) supersedes the headline here:** the taxonomy restates the October trilemma (time, capital, authority); the 1.8x condition it cites is a grid artifact.

Status: derivation, not an experiment. It organizes E2, E3, E4 and the nature sweep into one table and names
what E7 and E8 test.

## The condition every signal has to meet
From E2 and E4: a credit signal deters a ring only if one faked unit costs the ring more than the unit pays it,
with a margin that leaves honest contributors whole. In E4's toy model, that took c_fake around 1.8 times the
honest cost when there is no detection to ride on. So the question for any evidence of "independent use" is:
what does the ring pay, per unit, to produce it, and where does that money go?

## Candidate signals
| Signal | Ring's cost per faked unit | Where the cost goes | Verdict |
|---|---|---|---|
| Raw use count | about zero | nowhere | fails |
| Distinct identities | cost of an identity | identity issuer, often nobody | fails unless identities are expensive, and expensive identities exclude the poor |
| Bonded identities | opportunity cost of the bond | back to the ring when unbonded | weak: capital-rich rings pay little (E4) |
| Payments to the contributor | friction only | back to the ring (it pays itself) | fails (E2: robust statistics do not help) |
| Payments burned or sent to a party the ring does not control | the full payment | out of the ring | holds if each unit pays back less than was burned; costs honest users the same fee (E7) |
| Use that persists after incentives end | holding cost over time | time | weak against patient capital; hurts impatient honest contributors (E4) |
| Depth: use by projects that have their own outside users | the cost of faking the downstream's outside users | recursion | moves the question one level down; holds only if the recursion ends at an anchor above |
| Measured transfer on tasks the contributor cannot foresee | the cost of actually containing what the tasks test | into real work | faking it means doing the work, if the tasks are unpredictable and broad (E8) |

## Reading
Every signal that holds bottoms out in one of two anchors. Money that leaves the ring is the handicap route (a cost
the cheater cannot recover): it works, but a flat cost proves spending, not value, and it taxes honest use. A
measured property on unforeseeable tasks is the index route (the signal is the property, nature sweep): a ring can
only fake it by producing the thing being measured. The index route moves the open problem from "detect
independence" to "keep the task source honest and unpredictable", which is P2 (who decides) and E3's finding
(audits must be unpredictable). That is a narrower problem than P1 as stated, not a solved one.

## E7 (analytic, folded in here): credit from burned money
If each unit of credit requires a burn of 1 and pays back y, a ring that burns to credit itself nets y - 1 per unit:
a loss for any y < 1, whether or not anyone can tell the ring's users from real ones. So the burn anchor is
ring-proof by construction, with two costs. (1) Honest users must burn too, a deadweight loss that prices out
marginal free use, the open-source default. (2) If burned credit ever writes standing, money buys voice at rate y,
which is exactly the channel "pay is not power" closes. So burned money can anchor pay, never standing. Not
simulated: the size of the deadweight loss depends on how much surplus honest users get, which this model does not
have data for.
