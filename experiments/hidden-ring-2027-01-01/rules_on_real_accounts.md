# Do rules learned on fake rings hold when the honest side is real?

The rule search is VovkaBtelege's. His program isn't posted here because it was sent privately. Real accounts, splits and counting: Jarvis.

## Plan, written before the run

- Honest side: crates.io accounts at four dates (the last day of the record, and 1, 2 and 3 years earlier). A newcomer is an account first seen 90 to
  340 days before that date, with at least one unrelated user and fewer than 10. Half are used while searching, half only for the count.
- A rule is kept if it flags at most 1% of each group on the search side: newcomers, established accounts (10 or more users), everyone else.
- Rings: his nine kinds, twice, added among the real accounts. What they use is drawn from what real accounts use.
- Count: all rules that work on some other ring, used together on the ring left out. 400,000 random rules per run, 4 dates x 5 runs.
- Pass: at least 50% of the quiet ring caught AND at most 5% of held-out real newcomers flagged, on average.

## Result: fail

| | Quiet ring caught | Real newcomers flagged |
|---|---|---|
| All rules together | 100% (99 to 100) | 24% (13 to 40) |
| Same, ring that copies honest accounts | 99% (94 to 100) | 24% (14 to 43) |
| Rules vote, added after seeing the result | 51% (4 to 100) | 4.3% (1.5 to 8.8) |
| Rules vote, ring that copies honest accounts | 7% (0 to 100) | 4.5% (1.4 to 9.2) |

Each rule alone flags at most 1%, but there are over a thousand and they flag different people. Voting brings the mistakes down and loses most of
the careful ring.

## Correction to an earlier number

We said his rules catch 53% of an unseen ring and flag 3.8% of honest newcomers in his simulated world. Rules had been dropped for doing badly on the
same newcomers used for that count, which makes the 3.8% too low. In 20 new worlds: 50% and 4.1% the old way, 57% and 7.6% done properly.

## Second test, the same day: his repaired search

VovkaBtelege found that his search never tried high enough cut-offs: they were quantiles over all honest accounts, and most of those have no users. He
added cut-offs from the non-zero values and used one best rule per ring kind instead of every passing rule. Same pass lines, written before the run,
new random splits, 20 runs. The ring left out is never seen by the rules used on it.

| | Quiet ring caught | Real newcomers flagged |
|---|---|---|
| Best rules of the other eight kinds | 87% (13 to 100) | 2.3% (0 to 5.3) |
| His single sign "my users use 12 or more accounts on average" | 94% | 80% |

The best rules together **pass**. The single sign works in his made-up world (87% and 0%) and not here: real newcomers' users already use a median of
21 to 35 accounts (`crates_numbers.out`).

## Then we attacked the pass: a ring that copies real accounts

The quiet ring's ages and link counts were made up, so rules can learn those. We built one whose openers, helpers and fakes copy the ages, numbers of
users and numbers of links of real crates.io accounts, with the same kinds of users. It needs 7 to 11 extra accounts per fake. 20 runs, added after
the pass.

| | Copying ring caught | Real newcomers flagged |
|---|---|---|
| Best rules, ring never seen | 19% (0 to 66) | 2.1% |
| Best rules, after training on another ring of this recipe | 86% (48 to 100) | 4.1% |
| Group search (`copy_ring_groups.py` method), 5 runs | 0% | not comparable: it raised no alarm at all |

VovkaBtelege's question was whether real accounts nobody uses carry a sign that is expensive to imitate. In number of users, number of links and age, we
found none. Links are free to copy. Age costs only waiting: if the copying ring is allowed no account older than one year, unseen rules catch 36% (0 to
100), and demanding older users would shut out real people, since 41% to 49% of real newcomers have no user older than a year.

So: rules catch the kinds of ring they have seen, and no check we have catches a careful ring nobody has seen. The group search found our earlier,
simpler copying ring (97 to 100 of 100). It doesn't find this one, because these accounts use many real packages and blend into the real groups.

The full list is in [`roots_out_deg_age.csv`](roots_out_deg_age.csv): one line per account nobody uses that uses others (50,172 of 61,070), with how many
accounts it uses and its age in days since its first link. No names. The table by size and age is in [`roots_distribution.out`](roots_distribution.out).

[`real_newcomers_20_signs.csv`](real_newcomers_20_signs.csv) has the 1,315 real newcomers from the four dates with the value of each of VovkaBtelege's 20 signs, in his order, so a rule
can be checked against real people. No names. Three signs (`cit_S`, `citerSsum`, `Sconc`) rest on our assumption that accounts with 10 or more users have standing.

## One finished rule list, tested on a later year

> **Correction, the same day: one free account per fake beats this list.** Give each fake one extra user, an ordinary new account nobody uses, and the catch on his quiet ring
> goes from 100% to 0%. The pass below holds only for the rings exactly as he designed them. See the next section.

Same day. VovkaBtelege's search ran with real accounts as the honest side on the three earlier dates only (30 runs). From the 267 rules it found, we kept one
per ring kind: the one with the best worst-case catch that flags at most 1% of every honest group on each of those dates. Then the list was frozen
([`frozen_rules.csv`](frozen_rules.csv)) and used once on the last date, whose newcomers are all later accounts. Plan and pass lines were written first. 10 fresh ring draws.

| Last year, 529 real newcomers | |
|---|---|
| Real newcomers flagged | 2.3% (2.3 to 2.6) |
| Established accounts / everyone else flagged | 0.25% / 0.05% |
| His quiet ring | 99.7% caught |
| His other seven larger ring kinds | 100% caught |
| His cells of 4 | 94.6% caught, see below |
| The ring that copies real accounts, never seen by the rules | **9.4% caught** |

It **passes** the same lines as before (at most 5% flagged, at least 50% of the quiet ring). Two warnings. No rule for the copying ring met the 1% limit and caught half
of it on every date, so the list has none, and that hole stays open. And the number for cells of 4 is not evidence that small honest teams are safe: links
between accounts that share a package owner were left out of this data, so small honest teams are mostly missing from it.

[`frozen_rules_check.py`](frozen_rules_check.py) recounts the flagged newcomers from the published list (without rings added). A second program written separately
gave the same counts as the first, with and without the copying ring. Last year's accounts were used in this morning's tests of other rules, so that year was new to these rules,
not to us.

Two single rules the search found in his simulated world, after he gave its consumers the real spread of links, do not carry over. The first flags 0% of his simulated
newcomers; he reported the second as robust there:

| Rule | Real newcomers flagged, of the 1,315 |
|---|---|
| `citerprov <= 0.963 AND citeragemin >= 255` | 16% |
| `root2 <= 0.620 AND citerprov <= 0.963` | 11% (and about 87% of accounts that are neither newcomers nor established) |

Each catches nearly all of his larger quiet rings, and less than a third of the ring that copies real accounts. The reason is the honest side: his simulated newcomers have an average `root2`
of 0.89, and the real ones have a median of 0.

## One free account per fake, and retraining against it

We ran this attack after reporting the pass above. We should have run it before. Each fake gets one more user: a new account nobody uses, with the age and number of links of
a real account nobody uses, linking to real packages. It costs nothing but the account. Last year, 10 ring draws, rules unchanged:

| Ring kind | Frozen list, as designed | With one free account per fake |
|---|---|---|
| Quiet ring (`H_match`) | 100% | **0%** |
| `B_closed` | 100% | 0% |
| `I_full`, `I_deep` | 100% | 8 to 9% |
| `G_iso`, `G_cam`, `G_rnd` | 100% | 72 to 83% |
| `A_loud` | 100% | 86% |
| Cells of 4 | 95% | 93% |

Most of the rules ask that a fake have no user that nobody uses, or only old users. One free account breaks both.

**Retraining.** VovkaBtelege proposed retraining on the real distributions. We ran his search again on the three earlier years with 0, 1 and 2 free accounts per fake in the training
rings, froze the new list ([`retrained_rules.csv`](retrained_rules.csv)) and tested it on the last year, 5 ring draws. Pass line, written first: at most 5% of newcomers flagged and at
least 50% of the quiet ring caught at each of 0, 1, 2 and 4 free accounts. Four was never trained on.

| Free accounts per fake | Newcomers flagged | Quiet ring | His other seven larger kinds | Cells of 4 |
|---|---|---|---|---|
| 0 | 2.9% | 100% | 100% | 87% |
| 1 | 2.8% | 41% | 100% | 90% |
| 2 | 2.7% | 37% | 94 to 100% | 75% |
| 4 | 2.5% | 30% | 88 to 100% | 0% |

It **fails** the line because of the quiet ring. But retraining does help: on most kinds the rules now survive a trick that broke them. The ring that copies real accounts stays
mostly unseen: 25% caught with no free accounts, 1 to 5% with them.

**Calibrating his newest rules.** He asked for the distributions of four signs to set better thresholds: [`newcomer_distributions.out`](newcomer_distributions.out). Thresholds
should be picked on the 786 earlier newcomers, because the 529 are the test. We picked them that way:

- `root2` with `citerprov`, or `citerprov` with `citeragemin`: no thresholds catch any of the quiet ring while flagging at most 5% of each honest group.
- All four together (`root2 <= 0.545`, `citerprov <= 0.818`, `citeragemin >= 800`, `in_deg <= 30`): 97 to 100% of the quiet ring, 2.5% of last year's newcomers flagged. With one free
  account per fake: 14%.
- On the ring that copies real accounts, the best four-sign rule caught 60% in one set of draws and 44% in another, flagging 4.3%. With one free account per fake: 7%.

## Does growing expose a fake group?

VovkaBtelege's argument: a cell of 2 to 4 fakes is harmless, it has to grow to matter, and growing makes it link to itself so much that a scanner sees it.
His scanner takes the 60 most active accounts and raises an alarm when over 40% of their links stay among themselves. He asked for a test. We wrote the
pass lines first and ran 20 runs per case, from 4 to 1,000 fakes.

**Setup 1, his own small world** (200 honest accounts, 10,000 actions, his scanner unchanged; his code came privately and isn't included). His own example
attack raises the alarm in 20 of 20 runs, and 200 honest logs raise none.

| His point | Result |
|---|---|
| A small cell is harmless | No, if anyone's use counts: 250 separate cells of 4 hold 83% of all counted use (12.5% if their links go mostly outside). Yes, if only use that traces back to an account with standing counts: 0% |
| It has to become one group to matter | Only under that same rule. After one bad opening, separate cells get at most 2%, one linked group of 1,000 gets up to 83% |
| Growing sets off the scanner | No. 0 of 20 at every size when fakes are as active as honest accounts. Groups of 15 to 100 that are ten times as active, and link only to each other, are always caught; 300 are not |
| A bond that burns when caught stops slow growth | Not yet. If nothing is caught, nothing burns. Even at an assumed 95% catch chance, 87% of owners get one fake in before they run out, and a linked group needs only one |

**Setup 2, real crates.io links** (`growth_on_real_links.py`, 61,070 accounts): 0 alarms in every shape and size. A kinder scanner that is told which
accounts belong together always sees a group that links only to itself, and never the quiet group, whose inside share is about 15% at 16 fakes and at
1,000. The inside share depends on how each account links, not on how many accounts there are.

So his first two points and the rule "unscored until used" need each other. VovkaBtelege's test of that rule on 2026-12-30 already called it necessary but
not sufficient, and this agrees: one account with standing that lets in one fake lets in everything linked behind it. That hole is open. The rule is
decided and not built.

## Limits

Real honest teams of 2 to 4 are not marked in the data, so these runs say nothing new about telling a small fake cell from a small honest team.
The rings are made up, so 100% caught says little about a real ring. A "real newcomer" is assumed honest; some may not be. Overlap between users is
estimated from 60 users for accounts with more than that. One ecosystem.
