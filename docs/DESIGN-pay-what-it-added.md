# What work is paid for: what it added

Status: ruled 2027-01-02, designed, not built. The live node still scores the newness of the text and gives all of it to the first.

## The ruling

1. **Where work can be tested, it is paid for what it added to what was already there.** Take a learner that has everything published so far, teach one copy
   the new work, and compare the two on a test the author didn't choose. Where work can't be tested yet, being original opens the door and use sets the amount.
2. **One pot per discovery.** It is split between everybody who locked in their work before it was public. Being first earns no premium. A copy made later gets nothing.

3. **Works that only pay off together split what they make together** (the Shapley split). Copies are taken out by date first, because
   Shapley on its own gives a late copy half. The earlier work is topped up when the later one arrives, so nobody's earlier pay falls.

Part 2 rules the proposal in [DESIGN-layer-map](DESIGN-layer-map.md), section 4, which came out of Boardy's objection that paying only the first rewards racing.

## Why "added", and not "remove it and see"

"With and without" needs a stated without. We tried three on small learning brains (Bernhard Mueller's Cadence, 0.101.0), 15 brains at each of five lesson lengths.
Gains are in test accuracy.

| Compared with | The original | The same lesson, taught again | New work that comes second |
|---|---|---|---|
| what was already there | 0.22 to 0.28 | 0 at four lengths, 0.06 at the shortest | 0.19 to 0.25 |
| everything except it, once a copy exists | 0 at four lengths, 0.06 at the shortest | the same | not run |
| a useless lesson of the same length | 0.20 to 0.26 | 0.18 to 0.30 | not run |

- Removing a work and looking at the loss lets a copycat erase the author's pay.
- Comparing with a useless lesson pays the copy, because after the original a useless lesson does harm and a copy doesn't.
- **Limits.** The copy's zero is partly built in: a brain that has mastered a lesson can't gain from it again. The copy taught exactly the same thing. This is a toy
  task, exploratory, and no brain we have takes in ordinary code or prose.

## What we tried against it

Exact arithmetic on small cases (`split_rules.py`), except where a brain measurement is named.

| Attack | Result |
|---|---|
| Copy it after it is public, under any number of names | earns nothing |
| Two people really found it | half each |
| They overlap by half | each keeps their own part, the shared part is split |
| Cut one work into pieces | the same total |
| A real second finder locks in under nine names | **the honest finder is left with 10%** |
| Steal it before it is published, and publish first | **the thief is paid**; only a dispute can fix it |
| Two pieces that only work together | under part 1 alone the last one posted gets about 85% (0.438 of 0.521 and 0.459 of 0.521, measured on brains in the lab's EXP-18). Part 3 fixes it |
| Post a trivial first step that everybody needs | **it collects half of what each later work makes** |
| Supply the test tasks | **whoever supplies them decides**; see ARCHITECTURE.md, value measure |

## The price of part 3, and an idea for it

On the brains of the lab's EXP-18, part 3 pays the two pieces 0.271 and 0.250 instead of 0.083 and 0.438. That also pays foundations, which paying only for
what was added does not. But if a trivial first step is needed by 100 later works, it collects half of what each of them makes.

An idea, not tested: an obvious step is one a capable learner fills in by itself. If the learner can already use the later work without being taught the first step,
the two make nothing extra together, and the first step collects nothing. That would depend on how capable the learner is.

Also open: telling when many names are one person, and how long a locked-in work may wait before it is published.
