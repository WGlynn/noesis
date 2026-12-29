# Changing the measure: who can report a cheat, how a measure is replaced, and what earns standing

> **Status: 🔬 open. Nothing here is adopted, and no rule in the code changed.** Will has not ruled on any proposal
> below. Most of it comes from a review by Boardy, an AI agent, on 2026-12-28. Each point says whose it is. Two
> AIs agreeing is weak evidence, so where a claim could be run, it was.

Someone will find a way to cheat whatever rule Noesis uses to measure contribution. This note asks three
things: who can report the cheat, how the rule gets replaced, and what a person must have shown before their work
counts toward consensus.

## 1. Who can report a cheat

**The gap (Boardy).** Whoever can afford to file decides which cheats anyone hears about. A missed cheat costs nothing,
and a failed case costs the person who brought it.

**What we have.** `docs/DISPUTE-SLASHING.md` section 2 asks for earned standing *and* a bond sized to the target's
unvested value. So the people the measure already paid are the only ones who can object, and the biggest cheats cost
the most to report. The code checks neither: `challenge_admissible` admits a filing with no standing and no bond
(pinned in `node/tests/dispute_filing_gaps.rs`).

**Proposed, open:**
- No standing needed to file.
- Evidence a machine can replay needs no bond, only the price of storing it.
- A case that needs judgment takes a bond sized to the cost of the hearing, not to the size of the cheat. Several
  people can fund it.
- Anyone can record a claim without a bond. It has no power, but it stays on the record.

**Counting the claims nobody could fund.** A raw count can be spammed. Instead, draw some at random, hear them from a
common pot, and multiply the share that holds up by the number of claims. Boardy's objection: a small sample is mostly
noise. He's right. To land within half of the true share 95% of the time takes about 138 hearings if one claim in ten
is real, and about 1,521 if one in a hundred is. So spam can't bias the estimate, but it can make it too expensive to
get. Who fills the pot is open.

## 2. How a measure is replaced

**Proposed, open:**
- **A term that expires (Boardy).** A measure lapses unless a published test renews it, so a broken one only has to go
  unrenewed. Our addition: the test is computed, not voted, because the voters are the people the measure paid. That
  would change the provisional rule that standing decides the measure
  (`docs/DESIGN-governance-authority-tiering.md`, Tier 1).
- **The test (joint).** Predict which work later gets independent users. The predictions are frozen first and graded
  on one window published in advance, and the plain count of independent users is the score to beat.
- **Earned standing never lapses.** With no contribution weight on the books, stake holds the whole finality vote.
- **The bar rises with the number of entries.** If 100 useless proposals each have a 1% chance of passing by luck,
  there's a 63% chance at least one does.

**The backlog hole (Boardy).** If work done between two measures is "recorded now, scored later", whoever drafts the
next measure can buy support by promising to score that backlog well. His fix is to snapshot scores at the lapse and
let later measures lower them but never raise them. Ours is to score that backlog by the plain count, fixed in the
spec beforehand, so the next measure prices only what comes after it. The reason for the difference: credit has no
clock here, and a score that can never rise would shut out honest work whose use shows up late.

**The cost.** It's slow. Among crates.io packages that ever got an unrelated user, the median wait was 561 days.

## 3. What earns standing

**The problem.** Standing reads originality only, and random noise is original. In the run below, 100 posts of random
bytes earn 39,698 standing. An honest sentence earns 62.

**Boardy's proposal.** Ask nothing about the work itself. Standing accrues only when something else is built on it, by
someone who isn't the author, with at least one user outside the author's cluster.

The code already has that rule as a function, `vesting::independent_use_gate`. It isn't wired to anything. We ran it
on the shipped originality scores (`node/examples/use_gate_standing.rs`):

| Case | Originality only (today) | With the outside-use rule |
|---|---|---|
| 100 noise posts, nobody builds on them | 39,698 | 0 |
| 100 noise posts, two accounts in one cluster taking turns | 39,698 | 0 |
| 100 noise posts, plus **one** account that looks unrelated, taking turns | 39,698 | **39,301** |
| An honest sentence nobody has used yet | 62 | 0 |
| The same sentence after one unrelated person builds on it | 109 for both posts | 62 |

**What that shows:**
- It stops noise from a lone account, or from accounts we know are linked. That is a real gain over today.
- It doesn't stop someone with one extra account that looks unrelated. The two build on each other and 99% gets
  through. The price is one good-looking account in total, not one per post.
- This is the rule's best case. The function was handed the right clusters, and nothing in Noesis can work those out.

**What it costs honest people.** Of 58,653 crates.io packages created by mid 2021, 7.9% had a user with no owner in
common within a year, 14.7% within three years, and 20.4% by the time of the July 2026 data. We can't say how many of
the rest deserved one. But a ring can use its own work on day one. If every package counts the same, a ring that
passes the rule needs about 7% of all the work to hold half of what counts after a year, where without the rule it
would need half. The rule shrinks the honest side and leaves the careful fake alone.

**Is use separate from the worth measure, or an early version of it? (Boardy's question.)** Our answer, open: it's the
same evidence doing two jobs. *Did anyone outside need this?* is a yes or no, and it could decide standing. *How much
did it matter?* is an amount, and it sets pay. They should stay separate, because the pay measure is meant to be
replaceable. If standing read it, replacing the measure would rewrite standing.

**Where this leaves it.** The rule moves the problem onto telling who is independent, which is the problem Noesis
already has (`WASH-PROBLEM-INDEX.md`). Two things could sit on top, and neither closes it:
- **The user must have something to lose:** standing of their own, cut if what they built on turns out to be junk. The
  worth measure already takes a user's standing into account (`value_v6`), and the dispute design has the penalty.
  Both are for pay, not standing. It brings a judge back for disputed cases, and one earned account could still vouch
  for a lot of junk before anyone files
  (`vested_certifier_endorsing_garbage_open_gap`).
- **The genesis ramp:** contribution weighs little in finality until it is spread over unrelated lineages
  (`docs/DESIGN-genesis-ramp.md`, also Boardy's idea). That limits what an early ring can do with its share.

**Putting standing behind each vouch (Boardy, same day).** Treat building on someone's work as a vouch that it isn't
junk. The voucher's own standing is at risk, they can't risk more than they hold, and each further vouch in the same
window costs more. Asking only "is it junk?", and only when someone disputes it, is a much smaller question than "is it
good?". We simulated the rule (`experiments/changing-the-measure-2026-12-28/vouching.py`, a toy model):

| Ring growing from 16 to 16,000, nobody caught, every account passes as unrelated | Windows | Most vouches by one account |
|---|---|---|
| Two accounts vouching for each other | 128 | 125 |
| A fresh account for every post, one vouch per account | 10 | 1 |

- **The rising price slows the loud ring and misses the quiet one.** Any price that rises per account rewards using
  more accounts. Square-root voting has the same weakness.
- **It lands on honest people.** On crates.io in 2025, owners who started using 10 or more packages by unrelated owners
  made 77% of all such first uses.
- **A flat ratio can't be dodged by splitting.** Risk `X` for every 1 vouched for. A ring then shrinks only if more than
  `1/(1+X)` of its vouches are caught: half at `X = 1`, a tenth at `X = 9`. The cost is speed. All new standing, honest
  work included, can grow by at most `1/X` per window, which is about 11% at `X = 9`.
- **A vouch is only spent if it's caught.** Otherwise the standing comes free and is used again. If it were truly spent
  once, at one for one, total standing would never grow.
- **The visible fan is a real signal, for the loud case.** No owner in the 2025 data started using more than 339
  packages by unrelated owners, so 800 in a year would stand out. The quiet ring never makes a fan.

So it depends on the catch rate again, as vesting and clawback did (E4,
`experiments/brute-force-2026-12-19/E4-clawback`). One new hole: standing can't be sold, but a vouch can. A trusted
account that takes money to say "not junk" would let money buy standing, which Noesis rules out. Open.

**Random draws and one strike (Boardy, same day).** He took the flat ratio. Against bribes, he would draw the voucher at
random from standing holders, pay a protocol fee for the answer, give each claim a fixed number of draws, and close the
account of anyone shown to have sold a vouch or vouched for junk. The sums are in `random_draw.py`.

- **As the vouch itself, a draw loses the use signal.** A stranger's opinion replaces "someone needed this", so every
  claim gets a judge. The load is heavy: 50,130 new crates.io packages in 2025 and 7,782 owners whose work an unrelated
  owner had used. Five draws per package is about 32 reviews each.
- **As an audit, it fixes the weak spot.** Keep use as the vouch at 9 to 1, then send a random share of vouches to a
  drawn panel, chosen after the vouch is made. The ratio needs more than 10% of junk vouches caught. With five draws and
  one in ten of them bad, that means auditing more than 11% if honest drawees spot junk 90% of the time, and more than
  17% if they spot it 60% of the time. **The catch rate becomes something the protocol sets, as long as people can
  recognize junk.** For a careful fake, that is unmeasured.
- **A draw only stops deals made in advance.** A drawn person can look for the claimant and sell. So answers would have
  to be secret, so a buyer can't check what they paid for. Secret ballots are already the chosen direction for governance
  votes (`docs/DESIGN-sale-buys-nothing.md`, part 3) and are not designed yet.
- **A flat fee pays people not to look.** Known junk mixed into the draws would catch some of that.
- **One strike should be for a proven sale, not for being wrong.** If a mistake closes the account, someone who is wrong
  1% of the time has a 37% chance of lasting 100 answers. Proof has to be something the seller signed. Otherwise anyone
  could close an account by sending it money.
- **A hole in our own ratio.** An honest user who vouches risks 9 and gains nothing by being right. Paying for vouches
  gives a ring something to farm. Why an honest person would vouch is open.

**Free evidence, stake only on a contest (Boardy, same day).** His answer to that hole: a vouch is a signed "I used this",
evidence and not a bet, and the 9 is posted only if someone contests it. Auditors are paid from the loser's stake and
drawn from people who already vouched for the same claimant. A record of vouches that survived audits is the honest
voucher's reward. Sums in `contested_vouch.py`, crates.io counts in `jury_and_record.py`.

- **Evidence should be free. This part closes the hole.** Someone who used the work can say so and risk nothing.
- **The stake can't wait for the contest.** An account holding 9 that vouches for 100 junk posts, with half of them caught,
  loses its 9 and still ends 41 ahead. The 9 has to be set aside before the vouch counts.
- **It can be the author's 9 instead of the user's.** The author is the one who gains. Users sign for free, the author
  chooses which signatures to stand behind, and a ring still shrinks once more than 10% are caught. The limit of about
  11% growth per window stays too.
- **Past vouchers are the wrong panel.** They're the people the claimant already picked, and a ring's past vouchers are the
  ring. It also leaves gaps: of 3,714 crates.io packages that got their first unrelated user in 2025, 39.5% had an author
  whose other work already had five unrelated users. Keeping those people off the panel fits better.
- **Paying auditors from the loser's stake moves standing.** Standing is soulbound here, and this would let someone lose on
  purpose to hand it to a friend on the panel. If only a losing vouch pays, it also rewards always saying junk. Burning
  the stake and paying for planted cases judged correctly, good and bad mixed, avoids both. Who funds that is open.
- **A clean record is cheap to fake with true vouches.** 79.5% of the 180,854 first uses in 2025 were of packages that
  already had 100 or more unrelated users. Vouching for those is true, safe and says little. A record would have to count
  early vouches only. No vouch record exists in Noesis today.
- **Still open: the newcomer.** Someone with no standing has nothing to set aside, so somebody else has to back their first
  claim, and that must not become something money can buy.

**The newcomer (Boardy, same day).** His answer: nobody backs a first claim. It stays unscored until an outside user
depends on it and puts their own standing at risk. Auditors come only from people with no path to the claimant in the
vouch graph, and they're paid openly from a capped budget. Checked on crates.io in `newcomers.py`, where a use means a
published package that builds on someone else's.

- **Unscored until used is the right rule, and it isn't what the code does.** `docs/DESIGN-genesis-root.md` says every root is
  unscored. The code does that only for the chain's first post (`genesis_unscored`). Scoring never reads `parent`, so a
  rule for every root would be dodged by naming any parent, which is free. The gate has to be on use, not on being a root.
- **The panel doesn't break, it gets cheaper.** With no use there's nothing to audit. In 2025 a package's opening use was
  3,684 of 180,854 first uses (2.0%), so all of them could be checked: with five auditors each, 18,420 reviews, or 2.3 per
  owner with standing. The stake can then shrink. Junk loses money at a stake of (1-q)/q when a share q is caught: 0.67 at
  60% caught, instead of 9 at 10%.
- **The first user usually has nothing to put up.** Of 7,552 owners' first packages from 2022, 455 (6.0%) had an unrelated
  user within three years. In 91 of those 455 (20%) that first user had standing. Counting any later user with standing,
  158 (2.1%) got in, after a median of 462 days.
- **From an empty start it never begins.** If standing comes only from a use by someone who has it, a chain that starts with
  nobody stays at nobody. Started from the 83 owners who had standing by 2015, or from 10 of them, the rule reaches 39% of
  the owners that counting any unrelated use would, and 90 of the 455 first packages. The first user is the first voucher
  again.
- **Keeping early uses helps.** Record a use by someone without standing, and count it from the day that user earns some. That
  lifts 39% to 54% and 90 to 130.
- **"No path" leaves nobody to draw.** 99.7% of 6,956 owners with standing were in one connected group, and the median claim
  had 19 people left. Under his own rule that's by design, since all standing traces back to the same start. Leaving out
  everyone within two steps, and counting only each package's first ten users as links, keeps 98% of them. Three steps
  keeps 70%. Links to very popular packages say little, and a ring's links are to new work, so they stay visible.
- **Cap the uses that count, not the checks.** If the budget caps audits while uses keep counting, a ring can flood it until
  most go unchecked. Uses over the cap should wait.
- **Still open:** who counts on day one, when nobody has standing (next), and who pays the panel.

**Day one (Boardy, same day).** His answer: nobody inside is first. The first standing comes in from outside, claimed by
whoever controls an account with an older record, which is our own June design (`internal/thesis/DESIGN-claimable-attribution.md`,
designed, not built). Nobody is paid to be first. Governance stays off until more than one independent claim is in. The
distance to auditors is set by what it costs a ring to reach that far. Checked in `boundary.py`: a launch is placed at
1 January 2020 on crates.io, and only uses after that day count.

- **Bringing the first people in from outside works, and it doesn't take many.** Starting from 10 people who already had an
  unrelated user, all 40 random draws grew, and the median had 156 people with standing after 90 days. After five years it's
  about 4,000 people whether it started from 5 claims or 30.
- **The record has to show use, not activity.** Of 10,177 owners who had published something by launch day, 22.8% had ever
  had an unrelated user. Commits cost nothing, and git lets the author set their dates.
- **Controlling an account isn't having done the work.** Accounts are sold. One seller asks $35 to $90 for GitHub accounts
  five to ten years old (its own advert, December 2026, not verified). If a claim brought standing in, money would buy
  standing, which Noesis rules out.
- **So a claim opens the door and carries no weight. Decided (Will, 2026-12-28), not built.** The person's "I used this"
  counts, and nothing else comes with it: no vote, no pay, no standing until something of theirs is used inside. A bought account then buys one seat as a first
  user, and opening uses are few enough to check all of them. The run treats standing as yes or no, so it shows that
  the start doesn't need many claims. It doesn't test what weight would do.
- **"More than one" is too few, and it's a count.** Seven people are needed before one claim can be judged: the claimant, the
  first user and five auditors. At the start the people let in have to fill those seats, so a bought account could land on
  a panel too. Starting from two claims with a real outside user behind each, 45% of the draws didn't have seven within a
  year, and 20% never grew. Two accounts are also cheap to buy. In October Boardy argued against counts for this reason and
  proposed spread across independent lineages. `docs/DESIGN-genesis-ramp.md` is built on that (proposed, not built), and
  it fits here better.
- **The switch has to cover finality too.** In the code today the first contribution weight takes the full two thirds of the
  finality vote at once (`ARCHITECTURE.md`, finality mix), so switching governance off doesn't protect the first days.
- **Distance costs a ring nothing.** An account that has never touched the claimant in public is already far away. 98% of the
  people with standing are more than two steps from a claimant. Going further out removes honest people and leaves the
  ring: 20 hidden accounts are 0.3% of the pool at two steps, 0.4% at three and 4.5% with no path, counting each package's
  first ten users as links. Counting every use as a link they are 1.8%, 32% and 51%. The cost to a ring is earning
  standing on each account, and that's the same at any distance.
- **Still open:** who decides which outside records count, since taking only GitHub's would let one company choose who is there
  on day one (next); what a bad first user loses; and who pays the panel.

**Which outside records count (Boardy, same day).** His answer: admit properties, not platforms. A record qualifies if it's
publicly readable, tied to a key the person holds, and paid for by someone with no stake in Noesis. Take several platforms
from the start. Publish the clause, so a rejection names the property that failed and anyone can recompute it. And the gate
doesn't have to be neutral, it has to be worth nothing. Checked in `platforms.py`.

- **Properties and a published clause are better than a list.** A rejection anyone can recompute is worth having whatever the
  properties turn out to be.
- **His worry about one platform is real here.** He named GitHub and crates.io as two. All but 27 of 67,713 crates.io accounts
  carry a GitHub account number, and 92.4% of the packages with an unrelated user keep their code on GitHub.
- **"Tied to a key" shuts out most real work.** In 5,081 recent commits from 198 repositories, 12.3% were signed with the
  person's own key and 31.1% by GitHub itself. 73% of the repositories had none signed by a person's own key. The key can
  sit on the claim instead: the person signs the claim and shows control of the account.
- **One property is missing: someone else used it, on a date the claimant can't set, before the clause was published.** A domain
  with signed commits passes the other three with no user at all. Once the clause is public, people will make records to
  fit it.
- **A seat isn't worth nothing at the start.** First users open other people's standing, and the first seats fill the panels.
  A ring with 5 of 10 seats gets junk past a panel of five 47% of the time before it runs out of seats. With 5 of 20
  it's 5%. Keeping it under 1% takes 33 seats against a ring of 5, 109 against 10 and 306 against 20.
- **That only holds if a miss costs the seat.** If it costs nothing, a ring with four seats keeps trying until it gets through.
- **No number of seats is safe against someone who keeps buying accounts.** So what passes early could be provisional, and
  judged again by a later and larger panel before it counts for finality or votes. Tested next.
- **Still open:** how to show that seats are independent, what an honest first user who makes a mistake should lose, and who
  pays the panel.

**A ring that waits (Boardy, same day).** We asked what stops a ring that passes nothing until the panels are big and its
accounts look old. His answer: assume it waits. If every claim is judged by the panel that exists when it finally counts,
waiting only puts the ring where an honest late joiner is, and a bigger pool shrinks its share. A provisional claim that is
never judged again should expire instead of turning real. Checked in `waiting.py`, a simulation that takes its growth from
`boundary.py`.

- **Waiting buys nothing, as he says.** A ring with 5 of the first 10 seats that earns nothing more holds 0.3% of the seats
  after two years. To still hold half it would need standing on about 1,800 more accounts.
- **The ring that doesn't wait is the problem.** Judging again only helps if the later panel isn't the ring's. Suppose an
  account that passes early gets a seat at once, and the same ring files one junk claim per seat a day. It holds most of the
  seats after two years in 18% of 1,000 runs, and the later panel then passes its junk again.
- **Giving early accounts no seat doesn't fix it.** The later panel is then the same ten people, and junk that got through
  passes again more than a quarter of the time.
- **A limit on filing does.** At one claim per seat a week the ring ends with most of the seats in 1.5% of runs, and at one a
  month in none, even with 6 of the first 10. Honest growth in the first 90 days was about one new account per seat every 33
  days, so a monthly limit is close to slowing real people down.
- **An account can still be sold.** He counts standing as a cost that can't be bought. It can't move between accounts, but a
  holder can sell the whole account with its key (`docs/DESIGN-sale-buys-nothing.md`, under revision).
- **What should expire is the provisional status, not the claim.** Time passing should never turn a claim real. But if the
  claim itself dies, an honest author loses the work because nobody got to it. It should go back to unjudged and stay open.
- **Voting alike doesn't show a ring by itself.** Good judges agree with each other too. What sets a ring apart is agreeing on
  something a later panel overturns. So keep every vote, and take the seat from those who passed an overturned claim. Not
  tested.
- **Limits.** Honest judges always spot junk here, the ring can't block honest claims, and honest growth doesn't slow down
  when the ring gains seats. All three make the ring look weaker than it might be.
- **Still open:** telling a ring from a good panel before anything has been overturned, and who sets the filing limit.

There is also a rule to square it with: work that's hard to measure is held to a higher bar but can still earn
something (Will, 2026-10-19). Zero until someone uses it fits that, as long as the claim never expires.

## Reproduce

- `cargo run --release --example use_gate_standing` (from `node/`)
- `cargo test --release --test dispute_filing_gaps` (from `node/`)
- `python experiments/changing-the-measure-2026-12-28/hearing_counts.py` and `waiting.py`
- `python experiments/changing-the-measure-2026-12-28/vouching.py`, `random_draw.py` and `contested_vouch.py`
- `python experiments/changing-the-measure-2026-12-28/use_rate.py <cache>`, `honest_vouchers.py <cache>`,
  `jury_and_record.py <cache>`, `newcomers.py <cache>`, `boundary.py <cache>` and
  `platforms.py <cache> <dump>`, where the cache comes from `c1_crates_calibration.py` in [WGlynn/ETM](https://github.com/WGlynn/ETM) and a crates.io database dump

**Limits.** The noise test uses one seed, one post size and two accounts. The crates figures count every package the
same and use owners as of the dump, so two owners who work together look unrelated. Only published packages count as
users, so apps that depend on a package are not seen and real use is higher.
