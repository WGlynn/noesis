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

## Limits

The rings are made up, so 100% caught says little about a real ring. A "real newcomer" is assumed honest; some may not be. Overlap between users is
estimated from 60 users for accounts with more than that. One ecosystem.
