# Do the partial defenses add up? Results, 2026-12-29

> Status: open. A toy simulation; nothing here is built or adopted. The predictions were written first (`PREREG.md`, hash in
> `prereg.sha256`). Two reviewers then attacked the result and **broke the first headline**. Read the corrected version, not `stack.out` alone.

## The first result, and why it was too good
`stack.py` said that the use rule, 9-to-1 stakes, random checks and a 4-window wait together shrink a 10% ring to 2.9% if honest checkers can spot
all of its junk, and to 7.2% if half of it fools all of them. The reviewers beat it with moves the simulation had not allowed:
- **Cut junk small.** A work's chance of being checked grew with its size, so small pieces slipped through. Ring ends at 15% to 19% (`repaired.out`, row 1).
- **Keep doing real work** and add junk on top. Ring ends at 44% to 51% (row 2).
- **Test junk in private** and submit only what passes. The share that fools checkers is then the ring's choice, not a given.
- **Rent honest vouchers** (a reviewer's run, not repeated by us), who earn nothing for locking 9 to 1. Not repaired.

## After the repair (checks ignore size; the ring may do all of the first two)
`repaired.py`, exploratory, 6 seeds, ring starts at 10%. "None" means the ring does best by posting no junk at all.

| Works checked | Everyone spots its junk | 25% fools all | 50% | 75% | 95% |
|---|---|---|---|---|---|
| 12% | none | junk pays | junk pays | junk pays | junk pays |
| 25% | none | none | none | junk pays | junk pays |
| 50% | none | none | none | none | junk pays |

The line is arithmetic: junk stops paying when (share checked) x (chance a panel catches it) is above 1/(1+9) = 10%.

## Predictions
1. No single added layer makes the ring lose: held. 2. The full stack does up to c = 0.5: held in the run, **false once the ring may split its work**.
3. The full stack fails at a 40% start: held, and it already fails near 15% to 20%. 4. Honest people lose under 5% to false alarms: **failed** (9.7% and up).
5. At c = 1 nothing helps: held for the full stack. The kill rule (no better than stake plus audit) was not met.

## What it rests on, none of it shown
- People, or machines, look at a real share of the work. This brings a judge back.
- Panels keep up with the load, and lying or bribed members are few. From a 20% start the ring still grows, partly by condemning honest work.
- Honest people lock 9 to 1 without being paid for it.
- Dropped: auditing everything connected to a caught fake. Liars on panels turn it against honest people.

## The next test, with its line drawn now
Make careful fakes, let private testers throw out the ones they spot, and give the survivors, mixed with real work, to a separate blind panel.
- Panel catches **40% or more** of the survivors: checking a quarter of all work is enough in this model.
- **10% to 40%**: it takes checking more, up to everything.
- **Under 10%**: this route is dead at 9 to 1, and we say so.

Credit: Boardy proposed the use rule, stakes that can be lost, and random draws (2026-12-28). The question is Will's. The breaks are the reviewers'.
