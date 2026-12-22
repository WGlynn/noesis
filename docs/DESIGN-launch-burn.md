# DESIGN: the launch burn

> Status: **designed, not built** (2026-12-22). The burn was ratified on 2026-06-11
> (`COORDINATION-SCHELLING.md`, "Tie-in: fair launch") and confirmed on 2026-12-22. No code implements it
> yet. It is a consensus rule, so the code waits for approval of this design.

## 1. What it does

At a launch height `L`, published in the chain spec, all standing earned up to and including block `L`
becomes zero. Everyone, the author included, starts from zero at block `L + 1` under the same rules.

- Nobody is granted a first standing. The first contributors are the first people *admitted*, and they earn.
- Paying someone for work buys the work. It never sets their standing.
- The old blocks stay on the chain. Anyone can replay them and see the zeroing happen.

The first people admitted still have an advantage: they are early. The burn does not remove that. The answer
is to publish the list, and to publish the height at which admission opens, before launch.

## 2. The rule

The chain already has a smaller version of this. `Constitution::genesis_unscored` gives the chain's first
contribution no standing, while its text still counts as already said. The burn applies the same treatment
to every contribution up to `L`.

- New constant `launch_height` in `Constitution`. `0` means off, and behavior is identical to today.
- When block `L` is applied, the ledger records how many contributions it holds (`launch_cells`). This is
  computed from the blocks, so every node gets the same number.
- From then on, those contributions score zero in **both** places standing is computed:
  1. the ledger's attribution (`apply_transition`, which sets `Ledger::pom`);
  2. finality weight (`Node::finality_pom_weight`).
- `Ledger::pom` is part of the state digest, so a node that skips the burn stops agreeing with the rest.

In code: `pom_scores_with_oracle_unscoring` takes one unscored id today. It would take a set.

## 3. What happens to the old contributions

| Question | Answer | Why |
|---|---|---|
| Does old text still count as already said? | Yes | Otherwise the author could repost early work after launch and earn it back. |
| Can new work name old work as its parent? | Yes | The history is real, and rule 15 needs parents that are on the chain. |
| Can an old contribution earn from new work built on it? | No | The whitepaper (section "Fair launch and theft-resistance") already says burned standing is not restored. The scoring used today does not read parents; a later rule that pays parents must keep burned ones at zero. |
| Are deposits affected? | No | A refund depends on novelty, not on standing. |

**The cost, stated plainly:** real work submitted before `L` never earns standing. Contributors must be told
this before they submit. Work meant to earn should be submitted after launch.

## 4. The two other head starts

The ratified text burns "PoM-standing and state-value". Standing is not the only early advantage.

**JUL mined before launch.** If it survives, whoever ran the early miners starts with money, which is a
premine under another name. Proposed: at `L`, retire every JUL cell and start the supply count from zero.
Identity cells and the identity issuer's authority cell stay, because they carry no value and people need
them to take part.

**Stake.** The burn cannot fix this one. With no standing on the chain, stake alone finalizes blocks, and
that is the situation right after `L`. Today the validators and their stake are written into the chain spec
by the operator. Zeroing stake as well would leave nobody able to finalize block `L + 1`, so someone has to
hold it. So the burn makes *standing* start even; it does not make *stake* start even. Who holds
stake at launch, and how they got it, must be answered separately and published. This is open.

## 5. Keeping the height honest

- `L` is in the chain spec from block zero, so everyone who joins can see it coming.
- It is not an amendable field. Changing it means a different chain spec.
- It happens once. There is one constant, so there is no second burn to wipe out rivals later.
- Blocks are made when contributions arrive, so `L` fixes a block, not a date.

**Which chain.** The testnet has its own `chain_id`, and its blocks are not valid on another network. The
burn is therefore about the main chain's own early blocks: the main chain runs in public from block zero,
and `L` ends its trial period. Testnet standing does not reach it.

## 6. Tests the build must pass

1. `launch_height = 0`: every digest is identical to today.
2. At block `L - 1` contributors have standing; at block `L` everyone has zero, in the ledger and in finality.
3. A copy of a pre-launch contribution submitted after `L` earns zero.
4. A new contribution after `L` earns exactly what it would earn on the same history without the burn. The
   burn changes old scores only.
5. A node that replays from block zero and a node that ran live reach the same digest across `L`.
6. A reorg across `L` in either direction gives the same result as a fresh replay.
7. A contributor active before and after `L` keeps only what they earned after.
8. If section 4 is approved: no pre-launch JUL can be spent after `L`, and supply equals what was mined since.
9. Removing the filter from either of the two scoring places makes a test fail.

## 7. Open choices

1. Retire pre-launch JUL at `L`? Proposed: yes.
2. Who holds stake at launch, and how is it obtained? No proposal yet.
3. The value of `L`, and the height at which admission opens beyond the first group. Both should be public
   before block zero. Invites need a voucher with standing (`DESIGN-bootstrap-admission.md`, proposed, not
   built), so the first invites can only come after someone has earned some.
