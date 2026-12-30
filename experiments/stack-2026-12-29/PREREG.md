# Do the partial defenses add up? (written before any run, 2026-12-29)

Will's question: no single defense stops junk from earning, but we have many partial ones. Is the combination enough?

A ring already holds a share `r0` of standing, earned by real work. It uses that to vouch for its own junk. Assume the
worst about hiding: nothing in the record tells us which accounts belong to it.

Layers, all from our own notes, each switched on or off:
- **use**: work earns nothing until someone with standing vouches for it by using it. Always on (decided 2026-12-29).
- **stake**: a vouch locks 9 standing for each 1 it lets through, lost if the work is ruled junk.
- **audit**: 12% of new work goes to a panel of 5, drawn by standing. Ring members on a panel always lie.
- **wait**: work counts only after 4 windows; stakes stay locked until then.
- **thread**: when one work is caught, everything still waiting that its vouchers or author touched is audited too.

The number we don't know is `c`: the share of the ring's junk that fools every honest auditor. Swept from 0 to 1. For
the rest, an honest auditor spots junk 80% of the time and wrongly calls real work junk 5% of the time; 2% of real work
looks like junk (60%). Honest work grows 2% per window. 80 windows.

The ring takes the best of its strategies: spend all or a quarter of its standing each window; many small works or few big
ones; few accounts or many. "The ring loses ground" means its share at the end is below `r0`.

Predictions:
1. No single layer added to the use rule makes the ring lose ground.
2. The full stack does, at `r0` = 10%, for `c` up to at least 0.5. Stake plus audit without the thread stops working near `c` = 0.1.
3. At `r0` = 40% the full stack fails, because the ring sits on the panels.
4. With the full stack, honest people lose less than 5% of the standing they earn to false alarms.
5. At `c` = 1 nothing helps.

**Kill rule:** if the full stack isn't better than stake plus audit at any `c`, the combination adds nothing and we say so.
