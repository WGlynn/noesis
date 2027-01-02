# Security Policy

## Reporting a vulnerability

noesis is a pre-launch protocol; there is no public network and no funds at risk.
If you find a flaw in the consensus, value, dispute, or execution layers, please
report it privately rather than opening a public issue. Open a
[GitHub security advisory](https://github.com/WGlynn/noesis/security/advisories/new)
or contact the maintainers directly. We aim to acknowledge within 72 hours.

Please include: the component (`node` module or on-VM type-script), a minimal
reproduction (ideally a failing test against the suite), and the impact you believe
it has on a deployed network.

## Security model

noesis is designed so that the cheapest path to influence is to contribute, not to
attack — the attack surface is dissolved structurally rather than patched. Two
invariants carry most of the weight:

- **Don't let the attacker choose a security-critical input.** Every value the chain
  acts on — index identity, commit ordering, the finalization clock `now`, the
  validator set — is re-derived from consensus on-VM and rejected if it cannot be
  reconstructed. A free, transaction-chosen value is self-assertion, not a check.
- **History is verified, not trusted.** Novelty, similarity, and finalization are
  proven against committed state (a sparse-merkle novelty index, header-sourced
  time, the bonded validator registry), with classification that makes omission and
  stale-state attacks structurally impossible rather than merely detectable.

A standing internal audit of these surfaces lives in the design docs (see the
attacker-choosable-input audit and the per-mechanism critical-QA notes in `docs/`).

Risks outside the mechanism (whether developers want it, work built to attack its judge, who watches the security) are in
[docs/OPEN-RISKS.md](docs/OPEN-RISKS.md).

## Attack-class defense matrix

The idea (contribution as a conserved, measured quantity) is not the thing critics
attack — the execution is. The four classes anyone will probe are **gameability,
DoS/spam, double-spend, and chain rollback**, and behind them the capture of the standing set
(section 5) and the loss or theft of an identity's key (section 6). Each is mapped below to its mechanism,
its honest status (✅ built & tested · 🟡 designed, not built · 🔬 open problem), and
where to verify it. Status is the truth line; we do not round designed up to built.

### 1. Gameability of the contribution measure `v(S)` — ✅ built & tested (reference + runtime)
The whole protocol rests on `v(S)` being un-gameable: the cheapest path to score must be
to genuinely contribute.
- **Copy / padding / near-duplicate spam → 0.** Temporal-novelty scores a cell only for
  coverage novel vs all earlier-committed cells; the similarity floor zeroes near-duplicates
  (a few bytes flipped). Now enforced on the **live consensus path**, not just in the lib:
  `pom_scores_with_similarity_floor_q16` (`Constitution.theta_sim_q16`, default 0.95).
  Verify: `node/tests/gaming.rs` (identical-content ring, cross-block re-post, paraphrase-padding
  ring all bank ≤1 cell), commit `9dba5dd`, ROADMAP `(xx)`.
- **Reorder-to-steal-novelty → fails.** Novelty is assigned in canonical commit order
  (height, then XOR-seeded in-block slot), invariant to presentation order. `novelty_in_commit_order`.
- **Collusion / citation rings → detected + slashed.** Mutual cross-citation = circulation
  (`attribution_circulation`); directed k-cycles = Helmholtz–Hodge harmonic energy
  (`attribution_cycle_energy`); both feed a bounded `collusion_slash` that burns ring standing.
  Inbound-only edges can't frame a victim. Built and tested; the running node doesn't call it.
- **🔬 Open: the ring alarm also flags honest people (found 2027-01-02).** If Bob builds on Alice and Carol
  builds on both, there is no cycle, yet the cycle energy is 1/3 and `collusion_slash` charges all three. Two
  people who take turns building on each other are charged too. Only one-way trees are sure to stay silent. So the
  alarm is a reason to look, not a verdict, and the penalty must not go live as it is. Pinned in
  `node/tests/ring_alarm_flags_honest_work.rs`. This page said before that honest builders are spared; that was wrong.
- **✅ Fixed 2027-01-02: the on-chain finality rule could pass a vote the node refuses.** The fixed-point rule rounded
  the total weight down, which lowered the bar by a hair, and a unanimous vote could miss a bar of 100%. Now the votes
  round down and the total rounds up, so it never passes a vote that exact fractions refuse. It can refuse one that
  clears the bar by less than one part in ten million. Tested on about 29,000 random vote sets pushed to the line
  (`node/tests/fixed_point_finality_gap.rs`). The script is not live; the node still decides in floating point.
- **🔬 Open: repeats inside one submission are paid (found 2026-12-26).** Novelty compares a cell with earlier
  cells only, so one cell of a single repeated letter earns full standing per byte. Pinned in
  `node/tests/semantic_floor_gaps.rs`; fix designed, not built, in `docs/DESIGN-count-once.md`. The fix does not
  stop noise: random bytes keep nearly full credit with or without it. Making standing wait for outside use would stop
  a lone noise maker but not one with a second account that looks unrelated (99% gets through;
  `docs/research/changing-the-measure-2026-12-28.md` section 3, not adopted). Related: we found no consensus bound on
  the size of one cell. HTTP requests stop at 160 KiB, but a block travels in peer messages of up to 16 MiB.
- **🔬 Open: the score is not fair to people who arrive late (measured 2026-12-30).** On 11,645 posts by 4,086 people
  on one English site, 96.6% of the last tenth score zero, and the node's submit filter (`node/src/screen.rs`, 80% already
  seen) refuses 99% of them as near copies. It is the arrival that does it: the same posts mostly score when they
  come first. The 95% similarity floor cuts honest late writing, not only near copies, and taking it away is not
  enough. It does not stop cheats, since about 30 random characters lift the typical zero post above zero. No fix
  yet: larger pieces are fair to late posts and pay light copies and random words as much as honest work.
  `experiments/late-arrivals-2026-12-30/`.
- **🔬 Open — now precisely bounded (the honest core), two nested items:**
  - *Learned `v(S)` predictive power — upside, not the moat.* On real DeepFunding labels a learned
    measure over graph-topology features is **null** (~0.54 vs a 0.50 floor); a rich-feature judge
    (stars/age/funding) beats it at **~0.60** on the honest repo-disjoint split — a modest,
    popularity-shaped signal on *honest* labels, which is the wrong instrument for an *adversarial*
    claim. The moat is the **structural defense** (253/253), not the predictor. The general
    isomorphism-invariance gate (cand-A) stays open; the *demonstrated* relabeling axes are closed —
    `node/examples/adaptive_sim.rs` drives the real `value_v8` and reports depth-split / forged-edge /
    novel-content all at `g=0`, with paraphrase (a content-proxy gap) the one live rung.
  - *Mind-scarcity / wash-building — HCE-4, the deepest open item.* Relabel-invariance does not cover a
    ring of **genuinely-distinct, cheap minds** that actually build on each other's worthless content.
    Measured: **no graph-internal discriminant separates a competently-built wash-ring from a genuine
    collaboration** (`node/examples/wash_sim.rs`, 0% separation; the cyclic defenses catch only a wash
    *ring*, never a wash *tree*). This is the troll/bot problem: closing it needs two things from outside the graph,
    independence that costs something to fake and a worth test the contributor can't move, not any
    structural signal (the older framing was the scarcity of independent minds,
    `docs/DESIGN-mind-scarcity-asymmetry.md`; the current approach is in `ARCHITECTURE.md`, value measure).
    *Solution shape (🟡 designed):* manufacture a **periphery** — value vests only on realized use by
    capital-independent minds (anchor), carrying-cost + slash make patient wash negative-EV (the
    asymmetry is *rent*, not time), and a `v(S)` grounded on external-use labels ceases to be null
    (`docs/DESIGN-periphery-solution.md`). *Numeric case (harvest measured, rent/capital design params):*
    a closed wash-ring is negative-EV by construction, and a capital-faking ring is negative-EV below a
    named break-even independence-capital, residual = **Bitcoin-51%-class, priced not excluded**
    (`node/examples/periphery_sim.rs`). We claim un-gameability for the *demonstrated* vectors only, and
    name wash-building as open with a designed-not-built solution.

### 2. DoS / spam — split into two distinct threats (be precise here)
- **Economic spam (point-farming): partly built.** Flooding the chain with VARIATIONS (near-duplicates)
  scores 0 (class 1 above), so it is unprofitable by construction. VARIED junk does not score 0: novel
  coverage earns standing in proportion to its length whatever its worth (correction 2026-12-19; known since
  `docs/SYBIL-SURFACE-deployed-franchise-2026-07-19.md`). That is the open value problem, not a spam bound.
- **Validator sybil cost: ✅ built & tested.** Consensus eligibility requires `MIN_STAKE`; the number
  of eligible identities is bounded by `capital / MIN_STAKE` (`audit_a3_sybil_splitting_is_bounded_by_min_stake`).
- **Dispute/escalation spam: ✅ bounded.** A griefer spamming challenges pays doubling bonds (`2^k·B`)
  — see `docs/DISPUTE-SLASHING.md`.
- **🔬 Open: memory grows with accepted content (found 2026-12-26).** The queue cap below bounds waiting items
  only. The novelty index (`node/src/lib.rs`, `smt::NoveltyIndex`) stores every tree node on the path of every
  distinct window, up to 64 each, and never removes one. Measured in-process: one 70 KB cell of noise leaves
  206 MB, 300 KB of noise leaves 823 MB, and 61 KB of our own prose leaves 51 MB. So honest use fills a node
  too, only more slowly. Fix idea, not built: most of those nodes sit above a single leaf and can be computed on
  demand, which leaves the root unchanged and so needs no consensus change. Close this before a node takes
  submissions from the public.
- **🟡 Resource-DoS (the honest weak leg, now partially hardened):** flooding the node with *cheap,
  well-formed-but-worthless* submissions to exhaust mempool/compute is **unprofitable** (the economic gate
  scores it 0) and now **bounded while it waits in the queue** by a mempool admission cap
  (`Constitution.max_mempool`; `Node::submit` rejects admission once the pool is at the cap — a
  deterministic, economics-independent ceiling, ✅ built & tested:
  `runtime.rs::resource_dos_flood_is_bounded_by_mempool_cap`). The **economic teeth** — a commit-deposit
  refunded when the cell banks novelty / forfeited when it scores zero, making a K-DUPLICATE flood cost K·d
  (varied junk banks novelty and is refunded today: the open gap pinned by
  `tests/submission_deposit.rs::varied_junk_is_refunded_today_open_gap`; designed fix: refund on realized use) — is ✅ built &
  tested (L5: `runtime.rs` `check_bonds`/`apply_transition`, `tests/submission_deposit.rs`). Refund = the
  bonded cell stays live; burn = retire exactly one instance ⇒ conservation by construction. ⚑ activation
  is a governance act on a live chain, gated behind control binding (`Constitution::control_binding`,
  asserted in `Node::new`; a burn must not precede its auth-guard). Still-deferred + honestly flagged: header-binding of `bonds` and the non-empty-auth path.

### 3. Double-spend — ✅ built & tested (reference) / 🟡 deploy-coupled crypto
- Single-use UTXO retirement: a consumed authority/value cell is retired on apply, so a later block's
  existence check fails for an already-spent cell. **Within-block** and **cross-block** double-spend
  both rejected. Verify: `runtime.rs::token_txs_conserve_and_single_use`, tests at
  `runtime.rs:1190/1244/1312`, `intra_tx_double_mint_is_denied` (`ckb_vm_proven_e2e.rs`).
- Mint authority is *derived* from control of a consumed authority cell, never a self-declared field.
- **🟡 deploy-coupled:** the cryptographic nullifier set + on-VM UTXO-set retirement are the deploy
  layer; the reference model proves the rule, the on-chain enforcement ships at deploy.
- **A payment never recreates a token cell** (2026-12-21). A token tx output is refused if the same cell
  (`id`, lock, type script, data) is live, was ever spent or burned, or is already produced in the block
  (`runtime.rs`, FRESH OUTPUTS in `conserve_and_single_use`; tests `node/tests/token_cell_freshness.rs`).
  Before this, a recreated cell accepted its old signature again, so a signed payment could be replayed
  even with control binding on, and two identical live outputs both retired on one spend, which destroyed
  value. The identity is a full 256-bit hash because the payer picks the 64-bit `id` and could grind a
  collision. Cost: 32 bytes per retired cell, never pruned. Floor: reference node only; no on-VM script
  applies it, and genesis cells are not checked.

### 4. Chain rollback / finality safety — ✅ built (reference) / 🟡 on-VM mirror designed
- **PoW is excluded from finality.** PoW is probabilistic and reorgeable — a finality-safety hazard —
  so finality routes through `finalizes_pos_pom` (PoS + PoM only). PoW still secures production/ordering.
- **2/3 supermajority + anti-concentration:** both the PoS and PoM axes must clear a floor; no single
  axis (e.g. a PoM whale) can finalize unilaterally.
- **Stale-state + Byzantine-minority:** early-reject for invalid reveals, retention-decay on liveness.
  A validator that stays online but withholds its finality vote is not touched by retention-decay; the
  missed-finality-vote decay in section 5 covers it on the 2/3 bar (built in the reference, inert by
  default). Block production continues during any finality stall.
  A Byzantine minority cannot finalize; wrong-height / reordered / empty blocks are rejected. Verify:
  `node/tests/byzantine.rs`, `two_node.rs`.
- **A block is valid on one network, at that network's difficulty (2026-11-18).** Every block carries its
  chain id, bound into the PoW header digest, and `validate_block` refuses another network's block
  (`WrongChain`). Under PoW enforcement a seal must claim the chain's own bits (`Constitution::pow_bits`,
  `PowBitsWrong`) before its hash is checked. Before this a seal was checked only against the bits it
  named, so a producer could mine at a trivial target, `block_work` paid JUL and advanced the work clock on
  the bits the producer chose, and a dev chain log replayed onto the testnet. Both checks are in the
  rulebook, so the producer, a follower, a node booting from its log and a joiner all apply them. Reference
  node only: no on-VM script reads a block header. A chain id separates networks only if their ids differ.
  Verify: `node/tests/pow_enforcement.rs` (`a_seal_must_claim_the_chains_own_bits`,
  `a_block_names_its_chain_and_the_header_binds_it`), `ARCHITECTURE.md` (every block names its chain).
- **🔬 Equivocation accountability — same-epoch guard built, lasting penalty NOT wired.** The
  double-vote *predicate* (`consensus::is_equivocation`) and the `slash` primitive exist and are tested,
  but the live finality gate (`runtime::finalizes_pos_pom`) is a **stateless weight predicate**: it takes
  `voters_for` at face value with no cross-checkpoint vote-history, so it cannot itself detect that a
  voter for checkpoint A also signed conflicting B, and nothing on the finality path calls `slash`. This
  is by design for the reference stage — accountable safety in the Casper/Tendermint sense (identify +
  burn the ≥1/3 provably-faulty on a conflicting finalization) requires the round loop / multi-node vote
  aggregation that are themselves unbuilt (see gaps below), so the accountability layer follows them, it
  cannot precede them. The stated finality-safety thesis rests on the **anti-concentration floor** + the
  **un-gameability moat**, NOT on slashing (see `ARCHITECTURE.md:69-73`). Tracked open: `internal/CONTINUE.md`
  gap #6, `node/src/lib.rs:4110` (A4 GAP), `docs/CONSENSUS-REVIEW.md:92`.
  **Correction, 2026-12-24.** A separate path, `Node::checkpoint_finalizes_guarded`, does detect a voter who
  supports two checkpoints in the SAME epoch: it drops that weight before counting and reports the voter. Two things
  are still open. (1) The guard sees one epoch at a time: the same voters can finalize A in one epoch and a rival B
  in the next with nobody reported. Pinned: `node/tests/equivocation_cross_epoch_gap.rs`. (2) The penalty does not
  last: `slash` zeroes a validator in memory, but standing weight is recomputed from the contribution record
  (`Node::finality_pom_weight`). Direction chosen, designed and not built: signed votes that name their source,
  two-step finality as in Casper FFG, and a loss of voting weight and stake that grows with the share of weight that
  double-voted together. Authorship, credit and pay are never touched. This would deter double voting. It would not
  protect against gamed standing.
- **🟡 on-VM:** the finalization rule is recomputed in pure fixed-point and the on-VM type-script mirror
  is specified (`docs/ON-VM-FINALIZATION.md`); the live wrapper is wired and tested at the reference
  layer, the on-VM enforcement is the remaining build.

### 5. Capture of the standing set, and fork as exit: credit vs franchise

The question, raised by Boardy (an AI agent) in the 2026-10-19 review of the public explainer
(`docs/REVIEW-2026-10-19-ledger-explainer.md`): standing can't be sold, so a majority that captures it
faces no market price and has no exit. What answers 60%? In one line: **pay versus power. A fork keeps
everyone's pay and can revoke the captors' power.** Code cited here is the current sketch, not law.
Status words below: built (reference), designed, open. Throughout, a stall means FINALITY stalls:
block production continues during any finality stall, because production is never gated on
finality (the never-halt design goal, `docs/DESIGN-committee-attested-clock.md` section 7).

**The record and the franchise are different objects.**
- The attribution record (who built what) is history: signed, hash-linked, replayed. Finality weight is
  what the law computes from it. The sketch already keeps them apart: `Node::finality_pom_weight`
  (`node/src/runtime.rs:1198`) is its own map, filtered by the vesting cliff `W`
  (`Constitution.vesting_w`, `runtime.rs:68`) and by landed refutations (`runtime.rs:1215`), while the
  full attribution map still pays credit. A cell can earn credit and carry zero finality weight.
- A fork that carries the record keeps every credit fact. That is what kills fork-as-theft: copying the
  network credits the people in it. It does not have to inherit the franchise, because franchise is an
  output of the law and a fork is a law change. An honest minority can fork, keep everyone's credit, and
  revoke the finality weight of identities whose misconduct is on the record. That is clean for provable
  acts (equivocation, finalizing work a dispute later refutes). Censorship is harder to prove, and there
  revocation is a social judgment, as on any chain.
- This makes exit cleaner, not harder. In a stake system the last-resort exit against a captured
  supermajority is a social fork that edits balances to remove the attacker's stake: confiscation, and
  contested. Here the exit keeps the captors' credit for the real work they did and removes only their
  votes. A fork that pays everyone and strips only evidenced misconduct of power is hard to call theft,
  so builders can follow it.

**The capture premise is narrower than "60% wins".**
- Standing alone can't finalize. Finality needs PoS+PoM weight of at least 2/3 and each of PoS and PoM
  to supply at least half of its own dimension (`FINALITY_MIX`, `runtime.rs:1779`; `MIN_DIM_BPS = 5000`,
  `runtime.rs:1737`). A captured standing set also needs half the stake, so part of the price of capture
  is a market price, and honest capital holds a veto. The missed-vote decay below never weakens it.
- Capital's share of the vote is fixed, not bought (2026-10-21). The 2/3 bar weighs each side as a
  share of its own total (`finality::side_shares`, `runtime.rs:1758`, mirrored on-VM), so capital holds
  exactly 1/3 of the finality vote once contribution weight exists and all of it at genesis
  (`finality::capital_share`, `runtime.rs:1827`). Adding stake, or re-denominating it, moves no weight
  between the sides. Before this the mix weighed raw stake against raw novelty counts, so the balance
  depended on units: with the test numbers capital's share of the bar ran toward 0 as data accumulated,
  and with stake in a smallest unit capital would have owned the bar. Two keys follow: capital's power
  to decide is zero (it needs half of standing), and its power to refuse is a veto by more than half of
  stake. Published as a falsifier: on a testnet where contributors run voting nodes (not the single-node
  devnet, whose placeholder validators finalize alone) capital's share of the registered finality weight
  should read 1 until the first standing vests and exactly 1/3 after (heartbeat decay can only push its
  share of the live vote higher, since stake does not decay by default), while its veto does not fall
  at all; a block finalized without half of the stake, or without half of standing once standing
  exists, breaks the claim. The cost: the first vested standing, however small, carries the full
  2/3 at once, so a captured early contribution side plus half the stake can finalize. The ramp that
  would phase it in is not designed (`ARCHITECTURE.md`, finality section).
- Votes don't make invalid state valid. Finality chooses among blocks that already pass the rules
  (`validate_block`, `runtime.rs:1414`; the on-VM type scripts), so a finality majority can censor or
  reorder, not vote through a theft. Governance is a separate instrument (VIBE, `ARCHITECTURE.md:85`).
- Farm-then-spend has a delay: fresh standing carries no finality weight until it survives the vesting
  window `W`, and a refutation that lands inside `W` removes it (built in the reference, inert by default).

**The remedy ladder, cheapest first.**
1. The capital veto: the per-dimension floor. Built.
2. Disputes and refutation during `W`. Built in the reference, inert by default (`W = 0`).
3. Missed-finality-vote decay, for a group that stalls finality on the 2/3 bar by not voting while
   holding less than half of each dimension. Built in the reference, inert by default (below).
4. A social fork that revokes franchise on evidence and keeps the record. Not a protocol mechanism; it is
   the floor of every open chain.

**Missed-finality-vote decay (the inactivity-leak analog).** Built in the reference, inert by default
(`Constitution.leak_horizon = 0`, `runtime.rs:177`), not in the on-VM finalization mirror. Code:
`finality::VoteLeak` (`runtime.rs:1975`), `finality::finalizes_pos_pom_leaking` (`runtime.rs:2044`),
`Node::checkpoint_round` (`runtime.rs:1153`); tests in `node/tests/vote_leak.rs`. The decay scales
side shares taken against the unleaked totals, never shares recomputed after leaking (that would hand
a leaked side its full weight back).
- The gap. Heartbeat decay (`Constitution.horizon`, `consensus::effective_weight`, `node/src/lib.rs:4087`)
  keys to liveness, so a group holding more than a third of the combined finality weight that stays
  online and withholds its vote stalls finality on the 2/3 bar indefinitely.
- Trigger: a finality stall. The decay runs only while rounds end without a finalized checkpoint, after
  `leak_grace` stalled rounds (`runtime.rs:169`). While finality is live nobody is decayed, voter or
  not (`normal_operation_never_decays_anyone`).
- Rate: each stalled round past the grace, every validator that did not vote for this chain's checkpoint
  gains one missed round, capped at `leak_horizon`. Its weight on the 2/3 bar is scaled by
  `1 - missed / leak_horizon`, the same linear shape as heartbeat decay. Withholders holding 40% of
  each dimension are decayed out by round 6 with grace 2 and horizon 10
  (`online_withholders_stall_finality_without_the_leak_and_it_resumes_with_it`).
- Recovery: a voted round takes one miss off, and a finalized checkpoint clears every score. One vote
  does not reset a score, so withholders can't hold a stall by taking turns: with instant recovery the
  rotation in `leak_rotation_cannot_hold_the_stall` holds the stall for 300 rounds; with one-step
  recovery finality resumes at round 17.
- What it never touches: stake (`staked_balance`), credit, the attribution record, or the per-dimension
  floor. Ethereum's leak burns the stake of non-participants; this one decays only the vote on the 2/3
  bar, which keeps the 2026-07-10 ruling that silence costs the seat, not the stake
  (`internal/DESIGN-block-logistics-mechanism.md`, section 8). The quorum floor stays anchored to the full
  registered base (via `consensus::finalizes_hybrid_floor_on`, `lib.rs:4222`), so below the floor
  finality still stalls.
- Ruling (Will, 2026-10-20; provisional, open to change on peer feedback): the decay never reaches the
  per-dimension floor, which keeps reading raw weights exactly as heartbeat decay leaves it. The reason:
  the protocol cannot tell a captor stalling finality from an honest side vetoing it, since both are
  "did not vote". A first version of this build relaxed the floor under the decay, and a refusing honest
  capital side then leaked out and a gamed PoM plus one dust capital vote finalized; no quorum floor
  stops that, because PoM is 2/3 of the finality mix. So a refusal by more than half of either dimension
  keeps a permanent veto (`a_refusal_by_more_than_half_of_a_dimension_is_a_permanent_veto`,
  `a_dimension_majority_keeps_its_veto_offline_or_online`). Finality stalls, blocks keep coming
  (`block_production_continues_during_a_finality_stall`), and the remedy is rung 4: the social fork that
  keeps everyone's credit and revokes evidenced captors' franchise. The cost: that case gets a social
  answer, not an automatic one.
- Ruling (Will, 2026-10-21): **a finality stall over a wrong finalization.** The choice is one dial, how
  long a side must stay silent before its silence stops counting as a "no" on the per-dimension floor,
  and it is set to forever for now (the 2026-10-20 ruling unchanged). The known cost: an absent majority
  of one side (offline, not refusing) stalls finality as surely as a refusing one. Boardy's expiring floor was
  considered and not adopted: a timer on the floor is a timer on the anti-plutocracy property, and a
  bond to hold it favors whoever has money. A testnet where contributors run voting nodes measures how often absence, as
  opposed to refusal, stalls finality (the single-node devnet can't: its placeholder validators never
  withhold); the window shortens only if that data says so. Reasons, the four offsets that make
  stalls rarer, cheaper, shorter and insured (designed, not built), and the revisit trigger:
  `docs/RULING-2026-10-21-stall-over-hack.md`.
- A departure to rule on. The July note treated a vote for a competing valid proposal as participation.
  Here, as in Ethereum, it counts as a miss on this chain, because otherwise a group could hold the stall
  forever by voting for a decoy every round.
- Known risk, narrowed by the ruling. In a long network partition each side decays the other on the 2/3
  bar. Because each side still needs half of each dimension on raw weights, two disjoint sides can both
  finalize only on the knife edge of an exact half split in both dimensions; an uneven split finalizes on
  the majority side only. A quorum floor above 3/4 of the registered base removes even the knife edge
  (each side would need 2/3 of the floor, and their shares sum to at most 1), at the price that finality
  then always needs voters holding more than half the registered base
  (`partition_double_finality_needs_an_exact_half_split_and_a_floor_above_three_quarters_removes_it`).
  The default floor is 0, a deliberate inert default (`internal/PIN-quorum-floor-decision.md`), not a
  launch value.
- Scope limits, stated plainly. Rounds and votes are supplied by the caller (votes are not yet
  block-embedded), so two replicas agree on the decay only if they see the same rounds, the
  `Ledger::refuted` precedent. `checkpoint_round` does not run the equivocation guard. `leak_grace` and
  `leak_horizon` are uncalibrated and are not yet amendment fields.

**You can only leave a change you can see** (built in the reference node 2026-12-30, not yet run on a public
chain). Until then a node under changed scoring rules shared every block with everyone else and showed no error.
Each block now carries a hash of the rules it was made under and of the results it builds on, and a node that
differs on either refuses it and says which (`ARCHITECTURE.md`, "Every block names its rules"). This makes a
change visible; it does not prevent one, does not show a block maker leaving someone out, and does not help if
everyone installs the same changed program without looking. One team writes the only node software today.

**Cross-fork dedup is needed for merge, not for exit.** Two separated chains that each price a
contribution by their own downstream use are not double counting, the way two ecosystems can both depend
on one library. Dedup and import attestation are needed when chains merge (the reverse fork) or when one
chain honors the other's standing. Both are unbuilt (`docs/CONVERGENCE-REVERSE-FORK.md`, Status), so that
gap blocks the merge thesis, not exit.

**Open, and named on purpose.**
- Social finality is the floor. At the last rung a captured standing set is answered by a fork, as on
  every permissionless chain. The honest label for the admission model is Boardy's: open admission with
  certified weight, a third thing next to permissionless and permissioned.
- "Honest users will be the majority" has to be shown, not assumed. The evidence is adversarial: plant
  dishonest participants on an incentivized testnet (outside operators, real rewards), let them try to earn standing cheaply, and measure whether the
  mechanism catches them. Not yet run.
- **Money can convict a newcomer in the appeal court (found 2027-01-02).** The appeal mix gives contributors 0.10, stake
  0.675 and mining 0.225, so that honest stake and mining can overturn contributors who protect their own junk. It also
  works the other way. Three quarters of the stake and the mining can refute a newcomer's work that every contributor
  calls genuine, and nearly all the stake (98.8%) can do it alone. The guard from June protects only a defendant whose
  own standing defends them. The courts also still add raw units, which the finality vote stopped doing on 2026-10-21, so
  the real weights depend on how stake is counted. This breaks the rule that money never buys a say in what counts as
  contribution. Not live: disputes are not carried in blocks. Pinned in `node/tests/appeal_court_lets_stake_convict.rs`.
  Ruled the same day, not built: money may ask for one new hearing and never convict; contributors drawn at random
  decide (`docs/DESIGN-appeal-rehearing.md`).
- Monoculture is not closed. A majority that shares a prior can be honestly wrong together and slash
  dissenters. Partial guards: PoS must co-sign, and the reference dispute layer's appeal court
  down-weights the captured PoM axis (`Tribunal::AppealCourt`, `lib.rs:5172`).
- Decisions are priced nowhere. `v(S)` prices contributions, not votes, so an identity can farm the
  cheapest measurable contribution, pass the filter honestly, then spend its weight on one decision.
  `W` delays that; un-gameable `v(S)` (section 1, open) is what bounds it.
- No price and no short on standing capture. Partly answered by the stake half. Standing concentration
  is public and computable, so it is a visible gauge even though it is not a price.

**Social coordination as a fourth weight** (Will, 2026-10-19). PoW, PoS and PoM vote inside a law;
social coordination chooses which law, which is why it can override them, and it sits at the top of the
regress of decreasing authority (`docs/REVIEW-2026-10-19-ledger-explainer.md`, principle 3). PoM is that
social layer made measurable, so the fourth weight is PoM's unmeasured remainder: the judgments the
protocol can't prove yet, such as censorship or taste disputes. It shrinks as measurement improves (the
narrow-then-widen scope rule), and the record keeps it honest when it is used, because the social layer
decides on signed evidence instead of on who is loudest.

### 6. Loss or theft of an identity's key: rotation, freeze and cold-key recovery — built (reference node)

Standing is soulbound to an identity, so a lost or stolen key can't be insured or paid back; before
2026-11-18 an identity's hot key was also fixed forever. Wallet decisions A1 and A7 (Will 2026-11-17; the
approved design's decision 7), built in the reference node (`node/src/identity_key.rs`; full description and
the who-can-do-what table in `ARCHITECTURE.md`, identity keys):

- **The cold key is the root of trust.** It is committed inside the identity at birth and kept offline. It can
  freeze the identity at once, cancel a pending rotation, unfreeze, and request a new hot key.
- **Rotation (A1).** The current hot key signs a move to a new key (the page offers the next key of its
  series). It is pending for `key_change_delay_blocks` blocks (testnet 100, `chainspec.rs:77`), during which
  the current key keeps signing and the cold key can cancel it; then it takes effect, and from then on the old
  key signs nothing for the identity.
- **Freeze.** The cold key, at once: from the block that carries it the identity is credited nothing (the door
  refuses its contributions, and the rulebook refuses a block that credits it), its hot key signs no key
  operation, and a pending rotation cannot take effect. Only the cold key unfreezes, and not while a rotation
  is pending, so a rotation pending at the freeze never takes effect.
- **Recovery (A7).** The cold key signs a request naming a new hot key. It takes effect after the same delay,
  retires the old key and unfreezes the identity. The hot key can cancel it only while the identity is not
  frozen.
- **The theft case, end to end.** A thief holding the hot key starts a rotation to his own key; the owner
  freezes, cancels the rotation and recovers. Every move the thief makes after the freeze is refused, his
  rotation never takes effect, and the owner's key signs T + 3 blocks after the freeze landed (at most 2T for
  T >= 3). Tests `the_cold_key_beats_a_thief_holding_the_hot_key` (rule level) and
  `the_cold_key_beats_a_hot_key_thief_through_the_routes` (door and routes). Neither key can stall the other
  forever: the cold key ends any back and forth by freezing.
- **In the rulebook.** All of it is checked by `validate_block`, so the producer, followers, store replay and
  joiners agree. A cold key that does not match the commitment, a replayed operation (its one-time index is
  spent), a cancel with nothing of its kind pending, a hot-key operation on a frozen identity, a second pending
  change started by the hot key, and two key operations for one identity in one block are refused.
- **One-time keys.** Counters are per key; a key operation's leaf can't be reused by a contribution, in the
  same block or later, and the reverse. Each hot key keeps its last leaf for a rotation, so a key that has
  used every other leaf can still rotate.
- **A leaked hot seed.** It is the backup of the whole series, so the next derived key leaks with it; the
  remedy is a freeze and a recovery, which puts in a key from a fresh seed.
- **What it does not defend, said plainly.**
  - A stolen cold key. The cold key is the final authority: a thief who holds it can freeze first and then
    recover, and the hot key cannot cancel a recovery on a frozen identity. That is the price of a root of
    trust that beats a stolen hot key, and the reason the cold key lives offline, on paper. Guardians (k
    signatures in place of the cold key) are designed, not built.
  - Speed. The delay counts blocks, which the testnet makes on demand; whoever makes blocks quickly shortens
    it in wall-clock time. That does not help a hot-key thief (the freeze is immediate), but it shortens the
    hot key's window against a cold-key thief who has not frozen. A wall-clock floor needs block timestamps
    under clock enforcement or a producer-side block rate (open).
  - A cancel names no target (it signs zeros where a rotation or recovery signs its new root), so a cancel
    that was signed but never carried can still cancel a later change of the same key generation until its
    signer's floor passes its index. Griefing only; the cold key can always run its change again.
  - Contribution authorship is still checked only at the producer's door (unchanged): a follower checks a
    contribution's key label and the frozen flag, not its signature, because the block does not carry the
    signature.
  - On-VM: no script knows these rules yet.
- Verify: `identity_key.rs` tests (rule level) and the `rpc.rs` tests from `an_identity_with_no_key_record_submits_exactly_as_before`
  on (routes, the theft scenario, the rotation leaf at the door, a follower refusing a forged key operation or
  a thawed freeze, restart replay).

### 7. The identity issuer's key, on a machine where AI agents run — built (the mint tool, 2026-11-18)

The testnet's soulbound identity issuer signs with a seed file on the maintainer's PC, where agent sessions
also run (`identity-mint`, `node/src/bin/identity_mint.rs`). In 2026's agent-wallet incidents the agent was the
attack surface, not the cryptography: a prompt-injected agent spent from a wallet it held, and agents and
malware read plain-text key files. The chain already bounds what this key can do: identities carry zero
standing and zero finality weight, and a soulbound tx moves only its own collection (`ARCHITECTURE.md`,
soulbound identities). Wallet decision A8 (Will, 2026-11-17) adds limits inside the tool. No consensus rule,
genesis or wire format changed; the dev and testnet genesis token cells are pinned against HEAD `f4a942f2`
(`genesis_token_cells_are_unchanged_by_the_issuer_key_limits`).

- **Sealed at rest.** The seed file is AES-256-GCM under PBKDF2-SHA256 at 600,000 rounds with a random 16-byte
  salt, the web wallet's scheme (`frontend/wallet.js`), with the file's public authority root bound as
  associated data (`identity_mint.rs`, `seal_seed` / `open_seed`). `identity-mint encrypt-seed` converts a
  plain file in place, in the web wallet's order: encrypt, decrypt and compare; write a sealed copy beside it
  and read it back; only then overwrite the file and read it back; then remove the copy. A plain file still
  works, with a warning.
- **The passphrase is not in a file.** The tool reads it from a console with no echo and refuses a pipe or a
  file, so an agent's shell, which has no console, cannot hand it over (checked: a piped passphrase is refused,
  exit 2). If the issuer sets `NOESIS_ISSUER_PASSPHRASE`, that is his opt-in and the tool uses it.
- **A typed confirmation for what is hard to undo.** A batch that re-tiers or revokes an identity, or mints a
  serial as revoked (which bars that address from an identity), any `--abandon-pending`, and a `--daily-cap`
  above the default sign only with `--confirm` and at least 8 hex characters of the operation digest that a
  `--dry-run` of the same batch against the same chain printed. A dry run signs, writes and sends nothing.
  Mints at the identity and member tiers need no confirmation, as before.
- **A daily cap.** A state file signs at most 64 issuer operations per UTC day (each mint, re-tier or revoke
  counts one; `DEFAULT_DAILY_CAP`, one full mint tx). Over it, records wait as `deferred`; with none left the
  run stops (exit 6).
- **No one-time key signs twice, across chain resets.** The authority's keys derive from (seed, generation)
  only, so a chain reset to the same genesis puts the authority back at generation 0 under a key that already
  signed. The tool used to delete its record once a tx landed, so a re-mint on the reset chain signed a second,
  different digest with that key. Two Lamport signatures from one key let anyone build valid signatures over
  other digests mixed from the two (`one_mint_limit_of_the_lock_args_rule_is_real`); forging a chosen tx then
  still takes about 2^128 hash work, and each further reuse halves the exponent (derived in the wallet design,
  not measured). The state file now keeps each generation's signed tx (and the digest of any tx given up with
  `--abandon-pending`), and the tool no longer deletes it: at a
  generation whose keys already signed, a run re-sends that exact tx (unless a confirmed `--abandon-pending`),
  so a reset chain gets the issuer's earlier txs again in order, one per block, and fresh keys sign only past them.
  A generation whose keys signed with no copy kept is refused (exit 5). The fix is in the tool, so the genesis
  is unchanged. Test `after_a_reset_the_tool_resends_what_each_key_signed_instead_of_signing_again`: red at
  `f4a942f2` (the tool exited 0 after signing a second generation-0 digest), green now.
- **What it does not defend, said plainly.**
  - The passphrase is the gate, and the rest are limits behind it. Once the issuer opts in with the variable
    where an agent's commands run, the agent can run the tool; then the confirmation and the cap stop a blind
    or one-shot injected run, not an agent that runs the dry run itself and reads the digest. The confirmation
    checks that a person saw this exact operation; it is not a second key.
  - A program that drives a pseudo-console can type into the prompt. The console rule keeps the passphrase out
    of files, pipes and shell history; it does not prove a person typed it.
  - The state file is neither secret nor authenticated. Whoever can edit or delete it resets the day's count,
    and a deleted state file loses the record of what each key signed, so after a reset the tool could sign
    generation 0 again. One seed used with two state files (two machines) is the same risk. Keep the state file
    with the seed and back up both; after losing it, a reset needs a fresh issuer seed (a new genesis).
  - Sealing stops a reader without the passphrase. It does not stop malware that records the passphrase as it
    is typed or reads the seed from the tool's memory while it runs; memory is wiped on a best-effort basis.
  - `encrypt-seed` overwrites the file it converts. Copies of the plain text elsewhere (a backup, the file
    system's free blocks, an SSD's remapped cells) are untouched.
  - The interactive prompt itself (Windows `ReadConsoleW`, elsewhere `stty -echo` on `/dev/tty`) needs a person
    at a console to test; the automated tests cover its refusals and the opt-in variable.
  - Designed, not built here: a deny rule in the agent harness so agent sessions cannot read `*.seed` files.
  - The testnet faucet's seed is still plain text, read unattended at node start (open; `ARCHITECTURE.md`,
    testnet faucet).
- Verify: `cargo test -p noesis --lib identity_mint` (seal, migration, confirmation, budget, journal) and
  `cargo test -p noesis --test identity_mint` (the real binaries: the reset replay, confirmation and the cap,
  `encrypt-seed`, the genesis pin).

> **Reviewer's shortcut:** the two legs to press hardest are **(1) the `v(S)` un-gameability proof**
> (demonstrated for known vectors, isomorphism-invariance open) and **(2) the resource-DoS commit-deposit**
> (incentive removed; memory/compute now bounded by the mempool cap; the economic-teeth deposit is
> built at the reference layer but inert by default). We name both as open on purpose.

## Scope

In scope: the Rust reference implementation (`node/`, `onchain/`) and the on-VM
type-scripts. Out of scope (pre-launch): deployment infrastructure, third-party
dependencies' own advisories, and the prototype models in `research/`.
