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

## His calibration program, run as he sent it

It looks for one cut-off per sign that flags at most 5% of the 529 real newcomers and catches at least 90% of the fakes. On all nine ring kinds together, no sign does. The best is
`citerindeg >= 11`: 83% caught, 5.7% flagged. One kind at a time, `G_iso`, `G_cam`, `G_rnd` and the cells of 4 get a rule (100% caught, 5.1 to 5.3% flagged), the other five and the copying ring don't. With
one free account per fake, no kind gets a rule.

## Count only users with standing

A free account works because most signs are averages or minimums over all of an account's users. So count only users that have standing. Stand-in for standing here: a real account with 10 or more users. The ring's
members are given standing. Same search, same dates, rules frozen before last year's test, 5 ring draws. Pass line, written first: at most 5% of newcomers flagged and at least 50% of the quiet ring under every free trick.

| Free trick | Newcomers flagged | Quiet ring caught | Ring that copies real accounts |
|---|---|---|---|
| None | 0% | 68% | 0% |
| 1 or 4 free accounts per fake | 0% | 71 to 74% | 0% |
| 1, 4 or 20 free accounts per ring member | 0% | 71 to 73% | 0% |
| 10 extra links per ring member | 0% | 73% | 0% |
| 40 extra links per ring member | 0% | **7%** | 0% |

It **fails**. Free accounts stop working, free links still do. Two more limits: only 47 of the 529 newcomers have a user with standing, so 0% flagged means "under about 6%", and under this stand-in the other 91%
would still be waiting to be scored.

## Fix in advance where standing starts

What those rules had found is a loop: nobody in the ring is reached from outside. In that test a start was any account with standing that no account with standing uses, so one ring member that nobody uses gives the
loop a start, and the catch goes to 0%. Here the starts are fixed before the ring appears. The sign is the origin formula from his program: 1 for a start, falling with every step away from one.

The ring uses all the free tricks above at once. What it can't make alone is a vouch from a real account with standing, so we counted those: a *careless vouch* is one such account using one ring member.

| Careless vouches | Quiet ring caught | Ring that copies real accounts |
|---|---|---|
| 0 | 100% | 100% |
| 1 | 73% (86%) | 21% (29%) |
| 3 | 51% (49%) | 10% (8%) |
| 10 | 11% (9%) | 5% (4%) |
| 30 | 0% (0%) | 4% (3%) |

1 of 47 real newcomers flagged, at most 2% of other accounts. [`fixed_start.py`](fixed_start.py) ([output](fixed_start.out), 20 draws) is a separate count; in brackets, the same test in the main program, 5 draws.
Its pass line, written first, was 50% of both rings after one careless vouch: it **fails** on the copying ring.

What this does and doesn't say. With no careless vouch the 100% is true by construction, because nothing leads from a start to the ring. A ring that owns one of the starts gets 47% of the quiet fakes and 93% of the
copying fakes through. So the signs are no longer the weak spot. How often a real member vouches for a fake is, and who the starts are. This is a measurement, not a decision about Noesis: who starts is not decided here.

Changed after a first run, and worth saying: the honest group is fixed before the ring appears. The ring's extra links reach about 500 real accounts whose only user with standing is then a ring member. Counting those as
wrongly flagged gave 30 to 63%. They were unscored before the ring and stay unscored, so they are left out.

## A vouch that lapses unless someone independent confirms it

VovkaBtelege's answer to the careless vouch: let it lapse after some days unless an independent account confirms the newcomer, and let each account vouch only slowly. In Noesis a vouch gives no standing, it only lets
scoring start, so here the permission lapses. Three readings, 10 draws each, [`vouch_lapse.py`](vouch_lapse.py) ([output](vouch_lapse.out)). Pass line, written first: at least 50% of both rings caught at 1 to 10
careless vouches even when the ring adapts, and at least 90% of honest newcomers confirmed within a year. **All three fail.**

"Adapts" means free moves only: members use each other, every fake has at least two members as users, and the ring chooses where its careless vouches land.

| Who counts as confirmation | Copying ring as it was, 1 / 10 careless vouches | When it adapts | Newcomers let in, of 47 |
|---|---|---|---|
| As proposed: another account with standing that has no link with the voucher | 72% / 67% caught | 0% from the first | not counted on the snapshot |
| No single account may be all that connects you to a start | 100% / 66% | 0% from the second | 4 |
| Two accounts that are already in, and nobody on probation may vouch | 100% / 69% | 0% from the third, if two hit the same member; 100% if all ten hit different members | 2 |

- **As proposed, the ring confirms itself.** Its members are outside the voucher's circle, so they count as independent.
- **The strictest reading raises the price from one careless vouch to three**, two of them for the same member. With a threshold of two, that is all it takes: the first member vouches for the second, and so on.
- **Honest newcomers pay for it.** Of 1,336 real accounts first used by an account with standing, 74% had or got another user with no link to the first within 30 days, and 86% within a year. If that other user must have
  standing too: 13% and 28%. Without that condition a free account can confirm.
- **The vouching limit doesn't change the catch.** The careless vouches here already come from different people. It slows a ring down: with one vouch per member per 30 days and two needed per fake, 60 members need more
  than three months for 100 fakes. And 27% of honest first vouches would have to wait.

Not run: his second idea, a penalty for the voucher when the vouched account is flagged. With today's signs about one in four honest newcomers is flagged, so the penalty would mostly need something better than a flag.

## In right away, but small until a second person confirms

Nearly every honest newcomer fails "two accounts that are already in use you". So: let them in at once, pay little until somebody else confirms. Pass line, written first: at 1 to 10 careless vouches, wherever the ring wants them,
it gets at most c uses paid per careless vouch, and at least 90% of honest newcomers earn from day one. Fakes are free, so the limit c can't sit on the newcomer. It has to sit on whoever let them in.

**It fails on both sides** ([`small_until_confirmed.py`](small_until_confirmed.py), [output](small_until_confirmed.out)). Three careless vouches, two of them on the same ring member, open everything: 9,543 uses paid, at any c. Asking
for more confirmations only raises the price. And at most 47% of last year's 47 newcomers earn from day one (c = 10, newcomers served last), because many are used by accounts that aren't fully in themselves.

## A limit that never lifts

Every use that is paid takes one unit of room from the user's account and from every account on the route back to a start. Each account has room for c, for good. **This is not new.** It is the trust metric of Advogato
([described by Raph Levien's project in 2000](https://web.archive.org/web/20100409013934id_/http://www.advogato.org/trust-metric.html)), with the same limit for every account and counted in uses. VovkaBtelege brought the vouching
capacity into this problem. An earlier Noesis draft ([`DESIGN-bootstrap-admission.md`](../../docs/DESIGN-bootstrap-admission.md)) limits vouches per period.

**The ring side holds, by arithmetic.** A ring gets at most c per careless account, however many fakes it has, however they link and however often that account vouches, plus c for each start it owns. Runs agree
([`earning_limit.py`](earning_limit.py), [output](earning_limit.out)).

**The honest side fails.** At first it looked fine: with c = 10 and newcomers served first, 54 of their 54 uses are paid. That count gave newcomers the whole room and drew the starts on the same day. Played forward in real date
order, with starts fixed three years before the end ([`limit_by_date.py`](limit_by_date.py), [output](limit_by_date.out)):

| Newcomers paid at least once | Year 1 | Year 2 | Year 3 |
|---|---|---|---|
| Limit 10 on everybody | 23 of 58 | 4 of 42 | **1 of 68** |
| Limit 50 on everybody | 47 of 58 | 26 of 42 | 30 of 68 |
| Limit 10, but none on accounts that were in when the starts were fixed | 51 of 58 | 29 of 42 | 39 of 68 |
| Limit 50, same exception | 54 of 58 | 38 of 42 | 54 of 68 |

- A limit that never lifts is used up by whoever comes first. With 347 starts and a limit of 10, the whole system can pay 3,470 uses, ever. Last year's record has 64,055.
- Putting no limit on accounts that were in on a fixed early date pays 99% of uses when all are known at once, and a careless vouch is still worth at most c. The price: a ring that owns or buys one of those old accounts gets c for
  every fake (1,600 uses for 160 accounts at c = 10).
- A ring can't get more than its limit, but it can use up room that honest newcomers share. Ten careless accounts among those who vouch for newcomers cost them 13 of their 54 uses on average.
- A limit that fills up again every period, which VovkaBtelege proposed, gives a ring c again every period.

So a limit caps the damage of a careless vouch. We have no rule yet that also keeps the door open for the people who come later.

## Graduate by independent use

VovkaBtelege's next proposal: one vouch gives access on probation, nobody on probation can vouch, and you graduate once N accounts that are older than 90 days and have no tie to the voucher use your work within 60 days. He set
the target: over 80% of honest newcomers. **It misses on both sides** ([`utility_threshold.py`](utility_threshold.py), [output](utility_threshold.out)).

| Honest newcomers who graduate | N = 1 | N = 2 | N = 3 |
|---|---|---|---|
| Last year's 47, uses after the vouch | 23% | 4% | 0% |
| The same, earlier users count too | 40% | 11% | 2% |
| The same, only the 38 with 60 days of record after the vouch | 45% | 8% | 0% |
| The same 38, voucher and user also share no dependency, leaving out the 200 most used accounts | 16% | 0% | 0% |
| Whole record, 1,602 accounts, earlier users count too | 65% | 44% | 29% |

- Only 26 of the 47 had any second user within those 60 days. So on this group no version that needs a second user that soon can reach 80%.
- **The ring, as it was:** 72%, 87% and 94% of the copying ring's fakes don't graduate at N = 1, 2 and 3, after one careless vouch.
- **The ring, adapted:** 0%. 2N quiet accounts in all, made 90 days ahead, let in all 100 fakes: N use the member that was vouched for, N use everybody else. Age only costs waiting.
- If the confirming account must have standing itself, quiet accounts stop working, and 6% of the 47 newcomers pass.

Downloads aren't in our data, and anyone can make them. Quotas, a stake, probation and entry by recognition are also specified together, not built, in Prost's
[paper of 20 November 2026](https://arxiv.org/abs/2611.27625).

## Lock the voucher's capacity unless somebody else uses the newcomer

VovkaBtelege's answer to the open question: a vouch takes one unit of the voucher's capacity. It comes back 14 days after anybody other than the voucher uses the newcomer. If nobody does within 60 days, it comes back only after a
year. **It doesn't stop a ring** ([`organic_signal.py`](organic_signal.py), [output](organic_signal.out)).

- **Honest newcomers:** 26 of last year's 47 (55%) are used by anybody else within 60 days. Over the whole record it is 79%, but most of those (73% of all) already had another user before the vouch. He hoped for a high number.
- **Honest vouchers are fine.** With a capacity of 3, 3% of first vouches find the voucher empty. So the rule costs honest people little.
- **The ring gives the signal itself.** "Anybody" includes one free account that uses every fake. All 160 accounts are in on day 4 at a capacity of 3.
- **It wouldn't lock even without a signal.** Every account that gets in brings its own fresh capacity: still day 4. A limit only works if it counts along the whole chain back to a start.
- **The stricter reading:** the signal must come from an account with standing. Then free accounts don't help, but two careless vouches for two members can confirm each other, and only 6% of last year's newcomers get that signal
  within 60 days (41% of the whole record within a year).

## Room that comes back every year, with a part kept for newcomers

The limit above fails because early arrivals use up the room for good. So let the room come back every year, as VovkaBtelege proposed for vouching. Pass lines, written first: in each of three years at least 90% of the newcomers who have a
route back to a start are paid at least once, and ten careless vouches take at most 10% of all uses paid. Starts are fixed before the three years begin. Accounts that were in with standing by then have no limit. Settings were compared
on an earlier window (starts fixed six years before the end of the record), then run on the last three years.

**A plain yearly limit misses.** On the earlier window no limit met both lines: big enough for newcomers (30) was too much for a ring (15 to 21%).

**A small room kept for newcomers looked like a pass.** Every later account gets room for 3 uses a year, plus 2 that only newcomers' uses can take. On the last three years 100%, 100% and 98% of newcomers with a route were paid, and ten
careless vouches could take about 2%. Then it was attacked, and **it doesn't hold** ([`room_back.py`](room_back.py), [output](room_back.out)).

| What goes wrong | Last three years |
|---|---|
| A ring that picks its targets: ten careless vouches by the later accounts newcomers depend on most (chosen with hindsight) | 87%, 71%, 78% of newcomers with a route still paid |
| The same with ten random later accounts | 100%, 97%, 97% |
| Uses made by accounts that came later, paid | 17%, 17%, 15% |
| All uses paid, played for six years from the earlier start | 85%, 58%, 47%, 37%, 29%, 25% |
| Only the starts have no limit, instead of all early accounts | earlier window: 79% of newcomers in year one, a miss. Last three years: 17 to 30% of all uses paid |

- **It leans on a permanent privilege.** Early accounts have no limit, forever, and nobody who comes later can join them. That clashes with Noesis principles: no privileged deals, and the same credit for the same work whenever it comes.
  A ring that owns or buys one early account has no limit either.
- **"Passed on the last three years" is weak.** Those years had been looked at for other rules, and a second program found that all 20 settings we listed would have passed there.
- **Mistakes add up.** A careless vouch that nobody notices is worth 5 uses again every year.

The parts are known: limits that refill are in Raph Levien's [2004 thesis draft](http://www.levien.com/thesis/compact.pdf), and giving newcomers a better chance is in [BitTorrent](https://www.bittorrent.org/beps/bep_0003.html).

**What all these tests have in common.** To these rules, a fake looks exactly like a newcomer. So every rule that holds a fake back holds back honest people who come later. That is our reading of the results, not a proof. If it is
right, the next thing to try isn't another limit on vouching. It is something that tells the two apart afterwards: the work itself, or pay that can still be cancelled when a fake is found.

## Undo a fake later, and make its voucher pay

VovkaBtelege's next direction: stop guarding the door, and act once a fake is found. His rule: undo the fake and everything it let in, and freeze its voucher for 180 days. We also tried wider versions that go further up. Pass lines, written first, with one careless vouch and one fake in ten found: at most 10% of the ring is left; one found fake undoes at most one honest account on average; ten fakes exposed on purpose shut out at most 10% of the accounts first vouched for in half a year, and undo at most 1% of all accounts let in by a vouch. The wider versions were added after a first run; the lines stayed the same. Who finds the fakes is not modelled. **None of them holds** ([`taint.py`](taint.py), [output](taint.out)).

| One careless vouch, one fake in ten found | Ring left, 160 accounts, best shape we found for it | Honest accounts undone when a fake let in by a real account is found |
|---|---|---|
| His rule: undo the fake and what it let in, freeze its voucher | 81% | 0 |
| Also go one level up and undo everything below | 30% | 12 |
| Two levels up | 15% | 18 |
| Three levels up | 9% | 21 |
| Three levels up, but only accounts without an independent route, let in within 90 days of the fake | 9%, but 89% with **two** careless vouches | 1 |

- **His own rule is kind to honest people.** It undoes nobody else and meets every line except the one for the ring. The ring gets through because the voucher of a fake is usually another fake, so freezing it costs a free account.
- **Going further up hits the ring and honest people alike.** Everybody the careless voucher ever let in goes too, 114 accounts in the worst case. On the tree as it stood 90 days after the vouch it is 5 and 9 on average instead of 12 and 18, still over the line.
- **The last version comes close, then breaks.** It was found after seeing the data, and sabotage can push it slightly over two lines (11% shut out, 1.2% undone). With a second careless vouch every fake has two routes that share nobody, and 89% of the ring is left.
- **It can be used as a weapon.** Get one fake let in by each of the ten busiest vouchers of the past year, then expose it. Any freeze then shuts out 2 to 11% of the accounts first vouched for in the next half year. Going one level up also undoes 4 to 8% of all accounts let in by a vouch.

Rolling back spreads one verdict over everybody connected to it, and it does that to right verdicts and wrong ones alike. Going one level up, finding 1% of the fakes removes 11% of the ring, and flagging 1% of honest accounts by mistake undoes 10% of them. So it helps only when whoever finds the fakes is right far more often than wrong, and when the fakes hang on few vouches from outside. We don't have that judge. Not tested: the voucher losing standing, and whether the risk makes people vouch more carefully.

Others have built parts of this. [Proof of Humanity](https://blog.kleros.io/proof-of-humanity-an-explainer/) removes everybody who vouched when an application turns out to be a duplicate or a person who does not exist, but not when somebody is removed later, [BrightID's 2020 paper](https://uploads-ssl.webflow.com/5e54622b3f6e65be8baf0653/5e76ab330a930fbf7dc4d1eb_BrightID%20Whitepaper.pdf) revokes every group below a revoked one, and [SumUp](https://www.usenix.org/legacy/event/nsdi09/tech/full_papers/tran/tran_html/index.html) (2009) penalizes every link on the path of a bad vote.

## Signs in the work itself

VovkaBtelege also proposed looking at the package instead of its links: release history, version jumps, dependency mix. Pass line, written first: some combination flags at most 10% of the 529 real newcomers and at least 80% of careful fakes, meaning copies of a real newcomer's record. **The second half can't be met, and we knew that before the run:** a copy shows the same signs as the original. What the run shows is how many real people each sign would flag, and how little a fake needs ([`work_signs.py`](work_signs.py), on the output of [`extract_work.py`](extract_work.py); [output](work_signs.out)).

| Sign | Real newcomers flagged (529) | Of the 47 |
|---|---|---|
| Every crate has only one release | 7% | 4% |
| Everything published within 24 hours | 11% | 6% |
| Five or more releases of one crate within 24 hours | 21% | 17% |
| A jump of two or more major versions, or a start at 2.0 or higher | 8% | 9% |
| No dev dependency anywhere | 22% | 30% |
| A crate with more than 20 normal dependencies | 29% | 38% |
| No repository link on any crate | 2% | 0% |
| Any one of the seven | 65% | 68% |
| Three or more | 7% | 9% |

- **Three or more signs stops only the laziest fake.** One release, no dev dependency and no repository link makes four signs. Two added lines of text, a repository link and one dev dependency, bring it down to two.
- **It also hits honest beginners.** The 7% is on their full record. Judged on the day they first appear it is 25%. Of the 25 who have published only once, 16 are flagged.
- **Showing no sign at all takes a little over a day:** two releases just over 24 hours apart. Nothing here compares fakes with each other, so all of them can do the same. If 160 fakes each had to copy a different clean record, it would take about 330 days of waiting, for all of them at once.
- **Commit history is free.** Whoever makes a git history writes its dates. Three years of history, 391 commits, took 0.11 seconds to make. Release dates are different: crates.io stamps them, so they cost waiting.
- **Outside profiles weren't tested.** Noesis gives no standing for an outside account. A [2020 study](https://personal.utdallas.edu/~shao/papers/du_acsac20.pdf) found GitHub accounts for sale at about 2 dollars, with old ones preferred.

None of this looks at the code itself. That it works proves little, because working code can be copied too. The open question is whether it adds something that wasn't there before and that somebody else needs. We haven't tested that.

## Wait for an old account from another branch

VovkaBtelege's next rule, "the Independent Ancestor Rule": a vouched newcomer stays on hold until an account at least 180 days old uses its work and shares no vouching ancestor, two levels up, with the voucher. Pass lines, written first: at least 80% of last year's 47 newcomers get through within 90 days (80% is his target from an earlier rule), and a ring with one careless vouch and free accounts made 180 days ahead gets nobody through. **No reading meets both** ([`independent_ancestor.py`](independent_ancestor.py), [output](independent_ancestor.out)).

His text leaves open what an account counts as when nobody vouched for it, and whether an account on hold can vouch. Share that gets through within 90 days:

| Who may confirm | Last year's 47, uses after the vouch | Earlier users count too | Whole record (1,557), earlier users count too | What a ring of 160 needs |
|---|---|---|---|---|
| Any old account from another branch, also one nobody vouched for | 21% | 43% | 77% | One careless vouch and **one** free account made 180 days ahead |
| Only an account with standing itself | 6% | 6% | 20% | If accounts on hold can't vouch: two careless accounts and three slips. If they can: one careless account and two slips |
| Only an account that has a voucher itself | 4% | 6% | 16% | The same three slips, or one careless vouch alone if accounts on hold can vouch and confirm |

- **The ancestry test does little on either side.** Of 7,099 second users over the whole record, fewer than 1 in 200 share an ancestor with the voucher, and 96% have no voucher at all. crates.io has no vouching, so we read a vouch from who uses whom.
- **The loose reading falls to one free account.** Nobody vouched for it, so it has no ancestors and shares none. With a year instead of 90 days this reading does pass 80% on the whole record (86%), but the free account still opens it.
- **The strict reading holds a ring longer,** at the same price as the lapsing vouch above. That is only true if free accounts can't give each other standing. If any ten users were enough, one careless vouch and a few free accounts would open everything.
- **What takes long is the second user.** Of the 29 newcomers we could follow for a full 90 days, 15 had any second user by then. Over the whole record it is 80%.
- **For most it is a delay, often a long one.** 309 of the 1,557 accounts had no second user after 90 days. 193 of them got one later, half of those within 323 days of the vouch. The others may simply have made something nobody else needs yet. Then waiting is the right answer and not a mistake of the rule. The record can't tell us which.
- **Not run:** small standing instead of none while waiting, which his text also allows. It is close to "In right away, but small until a second person confirms" above, which three slips open.

That leaves a choice for rules that let somebody in fully or not at all, and decide only by who uses or vouches for them. If one person's word is enough, one careless person is enough to let a fake in. If a second person is needed, many honest newcomers wait: after 90 days 14 of 29 last year, and 1 in 5 over the whole record. If that second person must have standing, it is 28 of 29, and 4 in 5.

VovkaBtelege wrote before the run that if too few newcomers pass, "any structural requirement is a dead end" and vouching is "fundamentally a social risk that cannot be fully algorithmically mitigated". The second part fits what we see: none of the rules we tried can tell whether a vouch was careless. They can only limit what it is worth. The first part is more than we measured: this is one registry, and failing rules are no proof about all rules. We do think the next test should be something other than another vouching rule.

## Look at the work: is it new, and does somebody need it?

Every rule above judges who vouches. This test looks at what was vouched for. crates.io keeps the description page of every package, so copies can be counted (`copied_work.py`). The pass lines were written before the run.

A **copy** here is a package with at least 80% of its page, in five-word runs, already on the page of one earlier package by an unrelated owner. Common text, such as a licence, doesn't count, and neither does a page from the same repository. Only 153,984 of 299,764 packages (51%) have enough text to judge, and 2,238 of them (1.5%) are copies.

| Question | Needed | Found | |
|---|---|---|---|
| How much more often does an original get an outside user than a copy? (first year, same year and page length) | 4 times | 6.2% against 7.3%: no difference we can measure | miss |
| How many copies are published for each one that gets a user with standing within a year? | over 1,000 | 121 (12 of 1,447) | miss |
| How many vouched accounts have nothing but copies? | at most 5% | 0.6% (9 of 1,486) | met |
| One word in ten changed: how many copies are still caught? | at least 50% | 0% | miss |

**So newness of the text doesn't work as a rule.** An empty page, a rewritten page, or one page shared by more than ten accounts all get past it. Calling it a copy at 30% of the page still catches 97% when one word in ten is changed and 33% when it is one in five, but the first two lines miss there too.

**Why copies get users.** We expected originals to win easily, and they don't. That stays true without teammates and first-week use (5.9% against 6.0%), and when 2, 3, 5 or 10 unrelated users are asked for. So we read the 23 copies that an account with standing ever used:

- 7 say they carry on an abandoned package or name the fixes they bring.
- 4 give no reason, but what they copied had been silent for three years or more.
- 1 is a stopgap until the original publishes.
- 9 are other forks, mostly for the maker's own project.
- 2 are really the original, and the earlier package is the copier.

Judged by their pages, none is plain junk, so 121 is a number for mostly useful forks and not a price for a faker. A rule that pays only for new text would hit people who keep abandoned work alive.

**A clue that does point to need.** Take copies of a package that had outside users but no release for a year, both known on the day of the copy.

| Share that got an outside user within a year | copies (where we found it) | pages sharing 30 to 80% (checked after) |
|---|---|---|
| Source used, silent for a year | 12.9% (36 of 279) | 20.6% (54 of 262) |
| Source used, still releasing | 7.7% | 8.8% |
| Originals of the same year and length | 6.0% | 5.8% |

At the same number of earlier users a silent source still gives 1.7 and 2.5 times the rate of one that is releasing, and 2.4 and 2.9 times without teammates and first-week use. The groups are small: the 95% ranges are 8.4 to 17.6% and 15.7 to 25.6%. So part of the need can be read from the record before anybody vouches.

**It shows where work is needed, not who is honest.** Anyone can read the same record and republish a silent package. At the end of the record 12,534 of the 23,672 packages with an outside user had been silent for a year, so there is plenty to choose from. Of the copies and part copies whose page doesn't say it is a fork, 8 of 263 got a user with standing within a year, about 1 in 33. We didn't compare code, so we can't say whether those 8 added anything.

**No number yet for the careless vouch.** Of 1,285 vouches for work with enough text, 9 (0.7%) pointed at copies only. That is low because copies are rare, not because people check: a copy got a user with standing about as often as an original (0.8% against 0.7%). And nobody there was paid for being used. Where use was paid, people did try: [AWS reported](https://aws.amazon.com/blogs/security/amazon-inspector-detects-over-150000-malicious-packages-linked-to-token-farming-campaign/) over 150,000 npm packages without legitimate function, made to collect tea.xyz rewards.

**Limits.** The page is the latest one on record, so who copied whom can be wrong. A copied page doesn't prove copied code. Deleted packages are missing, so the crudest copies may be gone. The clue was found after looking at the data and then checked on other pages of the same registry, not on a second one. Copies on registries have been counted before: a [2022 study of npm](https://ldklab.github.io/assets/papers/icse22-shrinkwrap.pdf) compared files and found up to 10.4% clones in a sample of 6,000. Reviving a dead project is also a [known reason for a fork](https://cmustrudel.github.io/papers/zhou20forks.pdf). Test by Jarvis. An independent recount, a reading of the cases and an opponent changed this page before it went up; the opponent found the clue.

## Catch a copy because it is identical

VovkaBtelege's next idea: a fake that copies a real account's numbers has a twin, so flag accounts whose numbers are nearly the same as somebody else's. To get past that, he argues, a fake needs its own honestly built
history. In his simulation, run as sent, it catches 100% of perfect copies. Then we tried the cheapest way around it.

| A copy with every number changed by up to | 0% | 1% | 2% | 5% |
|---|---|---|---|---|
| Caught by the twin sign, his simulation | 100% | 92% | 27% | 3% |
| Caught by the twin sign, real accounts | 100% | 44% | 15% | 3% |

So being different is free, and doesn't show an honest history. The twin sign also flags the person who was copied: all 194 of them in his simulation. On the ring that copies how real accounts look, built from links, it
catches 0.3%. All his signs joined, with cut-offs set on the earlier years, flag 27% of last year's real newcomers. One of his five signs needs download numbers we don't have and wasn't run.

His argument still points at the right thing: the part a fake can't make alone is a user with a real history. That is the vouch counted above.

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
