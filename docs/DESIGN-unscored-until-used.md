# DESIGN: unscored until used

> **Status: the rule is DECIDED (Will, 2026-12-29). This design is draft 2, reviewed once by a devil's advocate, who broke draft 1. Not built,
> and not ready to build.** The running node still pays standing for anything new. Code pointers checked 2026-12-29 at `e37e8a34`.

**In one line: a post earns nothing until someone else who has standing builds on it.**

## Read this first: three problems with the rule on its own

**1. It makes a patient ring stronger.** Random noise earns standing today, and this rule ends that for anyone without a trusted account.
But a ring needs only **one** account with standing to open as much of its own junk as it likes. Most honest work is never built
on, so the honest side shrinks and the ring doesn't. Take a ring that holds 10% of today's score and has one such account, with nobody checking:

| Honest packages opened under this rule (crates.io) | Ring's share today | With this rule alone | Share of today's score that gets a ring half |
|---|---|---|---|
| 3.3%, within a year | 10% | **77%** | 3.2% |
| 7.8%, within three years | 10% | **59%** | 7.2% |
| 13.4%, by July 2026 | 10% | **45%** | 11.8% |

These are 58,653 packages created by mid 2021, ten starters, early uses kept, every package weighing the same
(`../experiments/unscored-until-used-2026-12-29/use_rate_holders.py`). Draft 1 counted any unrelated user and so understated the harm. A Noesis
post can name only one parent. Modelled that way, the one-year ring gets 87% to 94%. One thing pulls the other way: crates.io doesn't see private users.

A separate test agrees (Vovka, 2026-12-30). Fakes post random text and use each other's posts, next to one honest account. If anyone's use counts,
10 fakes score about 10 times the honest account. With the holder rule added to the same test (by us), they score 0 until a holder opens one of
them. After that single opening they are back to 10 times. Vovka's proposed repair is two checks together: the work has to pass a substitution
test, and its users have to be independent. For code, the first looks buildable. The second is the open problem.

**2. Being used is only a claim, and giving it costs the giver.** On crates.io a dependency is compiled in. In Noesis it is an optional
pointer (`Cell.parent`, `node/src/lib.rs:168`), and nothing checks that the work was used. Votes are shares (`side_shares`,
`runtime.rs:1963`), so a holder who opens a stranger's post makes their own share smaller and gains nothing. A ring opening its own posts loses
nothing. People do cite others for no reward, but the protocol gives them no reason to. So the crates.io rates may be the best
case. We have no clean repair, because paying people to open posts pays rings too.

**3. It can't stand on today's score** (measured 2026-12-30, `../experiments/late-arrivals-2026-12-30/`). This rule adds up today's score, and today's score
pays late arrivals nothing: on 11,645 posts by 4,086 people on one site, 96.6% of the last tenth score zero. Use can't lift a zero, so those posts stay
at zero however much they are used, and of 453 people who arrived in the last tenth only 32 could ever become holders. Someone who adds about 30 random
characters gets past it, so it shuts out honest people and not cheats. The amount has to come from somewhere else before this rule can be built.

## The rule

- A post is **open** when a post by a different account builds on it, that account is a **holder**, and neither post has been refuted.
- A **holder** is a starter, or an account with at least one open post that scores above zero.
- **Standing** is today's score, added up over an account's open posts. A closed post adds nothing. It stays on the chain, can still be used,
  and never expires.
- A **starter** is an account named when the chain begins. That gives it no standing. Its use of others' work counts, and its own work
  has to be used like anyone's.
- **Always recomputed from the starters:** open what they used, add those authors, repeat until nothing changes. This matters. Ten people who use
  each other's work, with one link to a starter, would otherwise stay in after that link is refuted.

Early uses count later: if someone without standing builds on your work, it counts from the day they become a holder. The order of steps doesn't
change the result (800 random histories, 12 orders each, in a Python model).

Draft 1 also required the newer post to be new. That is dropped. A corrected version of a long post scores zero, so honest fixes would not have
counted, while one random byte would have.

## What has to exist in the code first

1. **Refutations inside blocks.** Today they reach a node from outside, and the code says so (`runtime.rs:315`). Standing is part of the digest that
   nodes compare (`state_digest`, `runtime.rs:389`), so two nodes with different refutations would disagree about who has standing.
2. **A switch and a separate list.** Draft 1 made the list itself the switch. That was wrong. Standing is recomputed over the whole history
   (`runtime.rs:1799`), so editing the list rewrites the past. Emptying it would bring every noise post back at once.
3. **The list fixed at the start and tied to the chain.** Blocks carry only a chain id (`runtime.rs:1461`), so two nodes with different lists would
   accept the same blocks and count different votes.
4. **At least ten starters.** Two dead accounts would leave standing at zero forever. Two live ones are too fragile (next section).

Three places read standing: `apply_transition` (`runtime.rs:1799`), `finality_pom_weight` (`runtime.rs:1354`) and the sub-block gate
(`subblock.rs:134`). The on-chain script checks originality when a post is made and can't see later uses, so it needs its own design.

## What else goes wrong

1. **Stolen work.** A ring can take someone's unopened post, change it enough to look new, and open the copy. A real document put in capitals
   scored 3,506 of 3,997. The thief earns and the author stays at zero. A panel asked "is this junk?" would say no.
2. **Newcomers mostly never get in.** Of 7,552 owners' first packages from 2022, 130 (1.7%) opened within three years.
3. **Refuting one post closes everything that came through it.** On crates.io, the worst single post cost over a third of the new holders in 29% to
   35% of the runs that grew from 2 starters. With 10 it never cost more than about 11% (`one_refuted_post.py`). The same thing
   removes a ring whose way in is refuted, so we keep it.
4. **Closed posts can't be challenged.** A challenge needs unvested value (`lib.rs:4762`), and a closed post has none. A ring can pile up junk
   and open it all in one window.
5. **The first holder gets a huge vote.** The first standing takes two thirds of the finality vote at once (`FINALITY_MIX`, `runtime.rs:1930`). That
   is true today, and slow growth makes it worse. If everything closes, stake decides alone.
6. **Vouchers can be paid, and accounts can be sold.** Nothing here stops either.
7. **The deposit doesn't follow.** `submission_deposit` still returns the deposit on new junk. Holding it until use would take money from the
   94% to 98% of newcomers who aren't used within three years, so this design leaves it alone.

## Should it decide the finality vote?

A test from 2026-10-05 (`standing_and_finality_are_structural_novelty_only_no_value_layer_leak`, `runtime.rs:3522`) keeps the vote on originality alone,
so that whoever games pay doesn't also game the vote. Pay is meant to follow use. **For this signal, the rule removes that fence. It doesn't replace it.**

- **For:** random bytes earn the contribution vote today.
- **Against:** votes would exist only by descent from named accounts, and could vanish because someone else's post was refuted.
- **Middle way:** use the rule for standing people see, and for the genesis ramp, which decides how much contribution weighs in finality. Bring it
  to the vote itself later.

This is Will's call. The middle way looks safer to us, but it has a cost: noise would still count inside the contribution side.

## Before anyone switches it on

1. **Starters are named**, at least ten, with work that others already use. From such starters all 40 runs grew.
2. **The genesis ramp is built** (`DESIGN-genesis-ramp.md`, proposed).
3. **Opening junk costs more than it earns.** The candidate is 9 of your own standing set aside for each 1 you open, plus random checks. Starters
   have nothing to set aside, so each would need a few free openings, all of them checked.
4. **A panel can catch what a careful ring submits.** Junk is being measured in `../experiments/screened-fakes-2026-12-29/`, pass mark set
   beforehand. Stolen, reworded work is not in that test and needs its own.

If condition 4 fails, this rule should stay off until something else can do that job.

## What would the random checks look for? (Vovka, 2026-12-31)

Vovka took on the fake-work problem and found what condition 3 depends on. Status: tested in simulation only, nothing here is built.

- **Setting standing aside doesn't tell a ring from honest people.** The arithmetic is the same for both. A vouching cost that is simply spent
  has the same flaw: 20 accounts vouching for each other and 20 honest people came out equal at all nine costs we tried. Everything rests on
  a check that flags junk more often than honest work. At 9 to 1, that means junk above 10% and honest work below it.
- **A penalty for vouching for a fake beats a cost that is simply spent** (2027-01-01), because it lands on fakes that are caught. It still needs the
  check. In his model (gain 15 per honest newcomer, lose 50 per caught fake) a voucher who can't tell them apart does best by vouching for nobody
  once 27% of newcomers are fake. A ring's own voucher who mixes two honest newcomers with each fake is gone after about 8 rounds if 80% of fakes
  are caught. At 50% it's still there after 200 rounds in 82% of runs. Will decided on 2027-01-01 that vouching never
  earns standing. It may let a newcomer's work start being scored.
- **Vouchers who see only the record can learn to tell small rings from newcomers who already have users** (2027-01-01, his simulation, 20 seeds). They end
  up accepting 92% of honest newcomers and 14% of fakes. With 20 partner accounts behind the fakes instead of 3, they accept 46% of them. When no
  stranger uses the newcomers, which is the normal case, only 55% of the honest ones get in. A ring's own vouchers aren't driven out: the reward
  for vouching for honest newcomers pays for their fakes, and on average 4.5 of 5 are still there after 100 rounds.
- **Counting a newcomer's outside users isn't enough, because anyone can be an outside user** (2027-01-01). His next version learned to accept 89% of
  honest newcomers and 9% of fakes, and 100 decoy accounts only raised that to 25%. But a ring of the same 17 accounts gets 94% of its fakes accepted,
  more than the honest newcomers (90%), if each account cites the fake once and the fake never cites back. So it matters who the users are. This
  rule already counts only users with standing. The last point in this list tests that.
- **Discounting shared neighbours and mutual use stops a closed cell, not decoys** (2027-01-01). Vovka proposed weighting each use that way. We tried a
  simple version: a cell of 4 that only uses itself counts for nothing, but 15 decoys that each use the fake once, and are never used back, keep
  almost all their weight (14.8 of 15). It doesn't replace asking whether the user has standing.
- **Asking for several users with standing raises the price for the ring and for the newcomer alike** (2027-01-01). Vovka's last version counts each
  user by the square root of their standing and asks for a total. At his setting, empty accounts never pass, and a ring needs 4 average accounts
  where this rule asks for one. But nothing is used up, so the same accounts can pass any number of fakes. The square root also rewards splitting:
  9 weak accounts get through with 4.5 standing in total, where 4 average ones need 12. And few honest newcomers have that many users. On
  crates.io, 7.9% of packages get one unrelated user within a year, 1.3% get four and 0.4% get twelve
  (`../experiments/hidden-ring-2027-01-01/users_needed.py`). How many to ask for is not decided.
- **A bond that is lost when the fake is caught makes a good check stronger, but can't stand in for one** (2027-01-01). Vovka proposed that whoever lets
  someone in locks some standing and loses it if the newcomer turns out fake. The cost then lands on faking, not on entry. A ring of 20
  accounts with 5 standing each, locking 2 per attempt, gets about 2 fakes in if 95% are caught, 4 to 5 at 90%, 40 at 50% and 160 at 20%. Those rates are assumed.
  With his own gate (the bullet above) as the check, every fake passes and nothing is lost, because the standing a ring needs for the bond is
  also what gets its fakes past the gate. Honest vouchers pay for mistakes too: if 11% of honest newcomers are flagged, someone with 5 standing
  lets in about 16 before being locked out. Will leans towards this: losing standing for
  vouching for a fake "seems pretty reasonable. that way the vouching can cut both ways, helping honest while punishing dishonest"
  (2027-01-01). **Ruled 2027-01-02: whoever vouches for a fake loses half of what they put behind that vouch**, not half of everything they have, so an
  accident or a trick can't ruin them. Not built. What the arithmetic says (`experiments/vouch-half-2027-01-02/`):
  - Only the amount lost matters. With 9 put up for every 1 a fake brings in, losing all of it makes faking a loss once more than 10% are caught. Losing half
    needs 18%. Putting up 18 and losing half brings it back to 10%.
  - Our best link check catches 73% of a quiet ring and 21% of a copying ring after one careless vouch, and 11% and 5% after ten. So 9 with half lost holds at
    one careless vouch and fails at ten.
  - **Each vouch needs its own amount.** If the same 9 stands behind many vouches, 100 fakes pay even when 90% of them are caught.
  - Not decided: how much has to be put up, who says what is fake, who may vouch, and why anyone would vouch if it earns nothing.
- **Limiting how fast one account may let others in is a speed limit, not a wall** (2027-01-01). Vovka measured his own check against a quiet ring whose
  accounts have standing: 0 of 2,000 fakes caught. He then proposed watching for accounts that suddenly vouch for many empty ones. That is cheap for
  honest accounts: of 2,801 crates.io accounts with 10 or more users, 1.1% were the first user of 3 or more newcomers within some 30 days
  (`../experiments/hidden-ring-2027-01-01/openings_per_month.py`). But a ring of 20 accounts can stay under an alarm at 3 and still let in 40 fakes
  a month. All of crates.io had about 169 such first uses a month in the record's last year. Not tested: whether a ring limited like this keeps
  growing once its fakes can let others in.
- **Rules learned on some rings catch part of a ring they never saw** (2027-01-01; an earlier version added that the group search catches what
  fools the rules, which fails for a ring that copies real accounts, see below). Vovka let a
  program try 400,000 random rules built from 20 signs on nine kinds of made-up ring, and kept those that flag at most 1% of honest accounts. Used
  together on his quiet ring, which those rules had not seen, they catch 53% of its fakes and flag 3.8% of honest newcomers (20 worlds).
  **Corrected the same day:** that 3.8% was too low. Our test dropped rules that did badly on the same honest newcomers it then counted. With rules
  picked only on the others, 20 new worlds give 57% caught and 7.6% flagged (the old way gives 50% and 4.1% on those worlds). Cells of 4 stay
  invisible (about 4%). A ring that copies honest accounts closely gets past them: 0 to 5% caught, 6 to 8% of honest newcomers flagged, once the
  honest accounts differ from each other (measured the old way, so the honest figure is probably too low). The group search described below still finds that copy among real crates.io links: 97 to 100 of its 100
  fakes in every run (`../experiments/hidden-ring-2027-01-01/copy_ring_groups.py`). Not tested: a copy
  that also gets real users from outside.
- **With real accounts as the honest side, his rules catch every quiet ring but flag 1 in 4 honest newcomers: FAIL** (2027-01-01). Pass lines were
  written first: at least 50% of the quiet ring caught and at most 5% of real newcomers flagged. His rings were placed among real crates.io accounts
  at four dates, five runs each. Result: 100% caught, 24% of real newcomers flagged (13% to 40%). Tried afterwards, so not a pass: let the rules
  vote and flag only accounts many rules agree on. That averages 51% caught and 4.3% flagged, but it swings from 4% to 100% between runs, and a ring
  that copies honest accounts drops to 7% caught. The rings are still made up; only the honest side is real
  (same file as below).
- **His repaired search passes, and a ring that copies real accounts gets past it** (2027-01-01). He found his cut-offs had been set too low and used
  one best rule per ring kind. On real accounts, with the ring left out: 87% caught, 2.3% of real newcomers flagged, inside the same pass lines. Then we
  built a ring that copies the ages, users and links of real crates.io accounts: 19% caught if the rules never saw that kind, 86% (4.1% flagged) if
  they had. The group search finds none of it. So a check can learn known kinds of ring; a careful new kind still gets in
  (`../experiments/hidden-ring-2027-01-01/rules_on_real_accounts.md`).
- **"The code runs" is not that check.** Trivial working code passes it.
- **Signs in the record of who used whose work, and when.** He simulated 240 authors over 60 months and compared a ring of 12 with an honest
  team of 12. The useful sign was density: too many of the group's uses come from inside the group. "Used once or never" pointed the wrong
  way for an active ring that outsiders also use. We ran his program and got his tables (one cell differs slightly).

Then we attacked it, 100 runs per case, with each limit set so that about 1 in 10 honest teams goes over it:

| Case | Flagged by the density sign | Flagged by at least one of four signs |
|---|---|---|
| Honest team, fresh runs | 4% | 34% |
| Honest team that works together twice as closely | 50% | 69% |
| Ring that steers an extra 40% of its uses inside | 63% | 78% |
| Ring whose work no outsider uses | 100% | 100% |
| Ring no outsider uses, plus 48 helper accounts that use its work and each other's | 6% | 36% |

- **The signs catch a simple ring, and they make hiding cost more accounts.** In the last row the ring needed four helpers per member and got
  about 90% of an honest team's standing. We don't know the smallest number that works.
- **They see closeness, not fakery.** A close honest team looks like a ring. So does a newcomer: 92% of the 58,653 crates.io packages above had
  no unrelated user in their first year.
- **They don't close it.** What's left is who the helpers are, which is the independence problem again. The program was also told which 12
  accounts formed the group. A real record doesn't say. The next section takes that up.

### Can the group be found from the record alone? (2027-01-01)

Partly: a large ring that no outsider uses, yes in these tests; small cells, no. All rings here are made up, and nothing here is built.

Vovka answered with a scanner that isn't told who the group is. It takes the 60 busiest accounts and measures how much of their activity stays
among them. The measure is the useful part. The place it looks is not: a ring that isn't the busiest thing in the record goes unseen. In his
simulation, 15 accounts are always caught when they make 25% of all activity and never at 10%. The ring
with 48 helpers scores 32% against 31% for an honest record, and in the crates.io record an account needs about 4,100 links to be among the
busiest 60, where the median account has 11.

So we kept the measure and changed the search. Split the record into groups by who uses whom, without giving a size (Louvain). Then ask of each
group: of the uses it *receives*, what share comes from inside it? A group can't lower that by citing honest work, except by blurring the split.

- **In his simulated world** (20 runs per case), 58 of the 60 accounts in the helper ring land in mostly fake groups, where 100% of uses come
  from inside. The highest honest group in any run reached 70%. When a third of the ring's citations go to honest work, it's still 94%, and the
  ring's standing falls by about a third.
- **In the real crates.io record**, we hid a ring of 60 among 61,473 accounts, each as quiet as the median account
  (`../experiments/hidden-ring-2027-01-01/hidden_ring.py`). An alarm means over 90% of uses come from inside. Three runs per line:

| Ring | Fake accounts alarmed, of 60 | Real groups of 30 to 120 accounts alarmed |
|---|---|---|
| One group of 60, few links to real work | 60, 60, 60 | 1 of about 540 |
| One group of 60, three times as many links to real work as inside | 60, 60, 60 | 1 of about 550 |
| The same, with the search set to look for large groups | 60, 60, 0 | none, but almost no groups that size are formed |
| Six cells of 10 | 40, 40, 60 | 1 of about 545 |
| Twelve cells of 5 | 30, 45, 50 | 1 of about 545 |

Where it fails:

- **Small cells.** About two thirds of the real groups of 2 to 4 accounts that get used at all would raise the same alarm. See the next
  section.
- **Helpers with real users.** In the simulation, when half the helpers also do work honest people use, the share drops to about 80%, and honest
  groups reach 67%.
- **It shows that nobody outside uses the work, not that the work is fake.** An honest newcomer looks the same. We also don't know who is honest
  in the crates.io record, and no known real ring was tested.

### Small cells: look at who let them in (2027-01-01)

Vovka's point: a cell of three fakes and an honest team of three newcomers look the same, so the rule has to treat them the same. Both stay at
zero until an outsider with standing uses their work. He also expected that to force a ring into the open. That part holds only partly, because a
cell doesn't need helpers. It needs one account with standing to use its work, and accounts can be sold.

We put 60 made-up accounts in 20 cells of 3 into the crates.io record, let in by one real account picked at random. The group search above caught
them in 8 of 10 runs when each fake made 9 links inside its cell, and in 3 of 10 when it made 2 (that script isn't included here).

The account that lets them in is easier to see. Count, for each account, how many others are let in *only* through it. Among 2,745 real accounts with
10 or more users, 99% have a count of 12 or less, and the largest is 53 (`../experiments/hidden-ring-2027-01-01/opener_count.py`):

| Bought accounts that share the work | Typical count of each | Real accounts with that count or higher |
|---|---|---|
| 1 | 60 | none |
| 3 | 21 | 0.3% |
| 6 | 10 | 1.6% |
| 10 | 6 | 3.6% |
| 20 | 3 | 8.2% |

So this is a sign, not a wall. It says how many accounts with standing a ring must own before it looks ordinary, and some honest accounts would be
flagged with it. Not tested: openers with more than 100 users, a ring that grows slowly (the test ignores time), and any real ring.

## Credit

Boardy proposed scoring a post only once someone with standing depends on it (2026-12-28). `value_v6`, already in the code for pay, is a sliding version
of the idea. Vovka tested the rule (2026-12-30), showed that setting standing aside separates nobody without a check, and proposed and tested
the signs above (2026-12-31), the scanner whose measure the group search uses, the vouching penalty, the bond, the vouching alarm and the rule search (2027-01-01). He also saw that small cells
have to be treated like newcomers. Will made the proposal the rule. A devil's advocate agent found the free pointer, the stolen work, the node
disagreement and the list problem in draft 1.
