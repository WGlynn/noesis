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

## Limits

Real honest teams of 2 to 4 are not marked in the data, so these runs say nothing new about telling a small fake cell from a small honest team.
The rings are made up, so 100% caught says little about a real ring. A "real newcomer" is assumed honest; some may not be. Overlap between users is
estimated from 60 users for accounts with more than that. One ecosystem.
