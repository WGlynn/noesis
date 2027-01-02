# Appeals: money may ask for a new hearing, never convict

Status: ruled 2027-01-02, designed, not built. Disputes are not carried in blocks, so nothing here is live.

## The ruling

Stake and mining may not decide that someone's work is junk. They may ask for one new hearing. Contributors decide
it, drawn at random.

This replaces the convicting power of `DISPUTE_APPEAL` (stake 0.675, mining 0.225, standing 0.10) and also of the
full-mix court before it (`Tribunal::FullMix`), where money holds 0.40 and can tip a case that fewer than half of the
contributors support. What is wrong today is pinned in `node/tests/appeal_court_lets_stake_convict.rs`.

## Why the court had that power

To convict, the first court needs two thirds of all standing. A group of contributors with more than a third can
therefore protect its own junk. Stake and mining were given the appeal to break that. The cost is that they can also
convict a newcomer whom every contributor defends.

## A random draw alone does not fix it

Draw `n` seats in proportion to standing, one vote a seat. The draw copies the group's share, so under a two-thirds bar
the group still blocks. What breaks the block is a lower bar: a simple majority of the seats.

| Group's share of standing | Blocks a conviction, two-thirds bar, 101 seats | Holds a majority, 101 seats | 201 seats |
|---|---|---|---|
| 20% | 0.1% | under 0.0001% | under 0.0001% |
| 33% | 51% | 0.03% | under 0.0001% |
| 40% | 92% | 2.1% | 0.2% |
| 45% | 99% | 16% | 7.7% |
| 60% | about 100% | 98% | about 100% |

These are binomial tails for a group that votes as one, with every seat voting. Holding a majority means it can save its
own junk, or convict an honest person.

## The rule

1. The first hearing stays as it is: contributors only, two thirds to convict.
2. If it does not convict, the appeal court may order a new hearing. It weighs stake and mining, as now, and it can do
   nothing else.
3. The new hearing draws an odd number of seats in proportion to standing. Anyone whose own work builds on the target
   does not sit (`conflicted_juror_ids`). A simple majority convicts.
4. One new hearing for each case, and its result is final. Without that limit, money can keep asking until a friendly
   jury comes up: at 40% of standing and 101 seats, three hearings give 6% and ten give 19%.

## What it does not do

- A group with more than half of all standing can protect its own junk and convict anyone. Money could have stopped the
  first of those before. That is the price of the ruling.
- It trusts standing. Whoever can fake standing can fill the jury, and our tests show a careful ring can earn some.
- It does not make jurors good at judging. In our one test, a blind panel reading short summaries caught 0 of 12
  invented findings.

## Open before it can be built

- **Where the randomness comes from.** The block producer must not be able to choose the jury. A seed taken from secrets
  revealed in the same block can be steered by whoever reveals last.
- **Seats that do not vote.** Counting them as "not guilty" protects junk, and leaving them out lets a small group decide.
- **How many seats.** More seats are safer and cost more people's time.
- **Slashing jurors.** Jurors who voted against an overturned result lose standing today. With a simple majority, close
  cases get more common, so that rule would punish honest disagreement and has to change.
