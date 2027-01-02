# Does "with and without the work" pay a copy?

2027-01-02. Exploratory. Evidence for [docs/DESIGN-pay-what-it-added.md](../../docs/DESIGN-pay-what-it-added.md).

- `copy_pilot.py`, `copy_pilot.out`: 15 small brains at five lesson lengths (`python copy_pilot.py 15 50,100,200,400,1600`, about ten minutes). Needs Cadence 0.101.0
  (`3961509`), by Bernhard Mueller. The predictions are in the file's header, written before the run. Setting: the bandit of EXP-17 in
  [cadence-teachers](https://github.com/WGlynn/cadence-teachers).
- `split_rules.py`, `split_rules.out`: exact arithmetic on copies, co-finders, puzzle pieces, many names and the toll booth. Runs in a second. Case 4 and 5 use the
  averages measured in that lab's EXP-18.
- `split_many.py`, `split_many.out`: the same question with three or more works that need each other. Exact arithmetic, a few seconds.
- `convex_check.py`, `convex_check.out`: when the rule gives the plain Shapley value, and works that arrive as one group.

Each brain learns the right answers on four of eight situations. A copy teaches the same four again, new work teaches the other four, and a useless lesson rewards coin flips.
