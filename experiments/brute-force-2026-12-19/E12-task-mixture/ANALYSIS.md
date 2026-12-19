# E12: who sets the task distribution? A capped mixture instead of a decider (2026-12-19 ~16:50 CT)

> **Same-day review (REVIEW-round2.md) supersedes the headline here:** the capped mixture is dilution, not a bound, and not the finality floor (a conjunction with vetoes); a funded ring can hold three of four sources; paid demand reopens money-to-standing. The October conjunctive-anchor design stands stronger.

Status: derivation and design candidate, built on E11's measured bound. Not built, not simulated beyond E11. A
binding design choice for Noesis is Will's call; this lays out the option.

## Where the chain ended
E11: tests drawn after the contribution is fixed remove answer keys, and drawing them from real-use traces makes
the score track usefulness. A party that controls share q of the task distribution can tilt a contribution's score
by at most about q times (1 - its true usefulness): it chooses which inputs get tested, never makes failing code
pass. Demand (is it wanted) still depends on who supplies the distribution. That is P2.

## The candidate: no decider, a capped mixture
Draw each test round from a mixture of independent task sources, each capped at share c of the draw:
1. **Paid demand:** tasks posted with a burned fee (E7: a ring that pays to steer loses the fee). Money steers which
   problems get tested; it never writes standing directly.
2. **Downstream traces:** real inputs from projects that depend on the contribution (P1 applies to these sources too,
   bounded by their share).
3. **Spec draws:** inputs generated from the published spec alone; no demand information, but immune to trace
   poisoning (and gameable by support-fitting, E11 H2, which the other sources dilute).
4. **Standing-weighted requests:** tasks proposed by contributors in proportion to earned standing, capped so
   incumbents cannot set the agenda alone.

If a captor controls sources summing to share Q, the tilt it can buy on any contribution is at most Q times
(1 - usefulness), from E11. With every source capped at c, capturing j sources buys at most j c (1 - usefulness).
At c = 0.25 and one source captured, a contribution that is 70% useful can be shown as at most about 77.5% useful,
and only on inputs it actually handles.

## Why this shape
It is the same move as the finality floor (no single dimension decides, each is bounded), applied to the task
distribution, and the same shape as nature's answers in the sweep: the immune two-signal rule and honeybee quorums
both act only when independent sources agree, and neither lets one source decide. E3 adds two rules the mixture
must keep: sources are weighted by calibration against outcomes, never by agreement with each other, and their
draws are unpredictable to the judged.

## What is still open
- The caps bound capture; they do not stop collusion across sources. A captor of every source is unbounded.
- Paid demand prices out needs nobody pays for, the Log4j case. The other sources carry those, which is why no
  single source should dominate.
- Who sets c and the source list is itself a governance choice (the constitution tier, not a vote by the judged).
