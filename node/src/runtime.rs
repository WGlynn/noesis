//! Node runtime — the replicated state machine that turns the mechanism library into
//! something two participants can RUN and CONVERGE on. The library proves each rule in
//! isolation (235 unit tests); this module wires them into a node a peer can replicate.
//!
//! LEAN BY DESIGN (Bitcoin-simplicity, CONTINUE.md constraint): this is ORCHESTRATION
//! ONLY. It re-implements no mechanism. It composes four existing pieces —
//!   1. consensus-sourced ordering  (`commit_order::canonical_order`)
//!   2. the attribution gate        (`pom_scores` / temporal-novelty; the value gate is
//!                                    the v2 swap-in, see ROADMAP)
//!   3. the novelty index           (`smt::NoveltyIndex`)
//!   4. PoM-weighted finalization   (`consensus::finalizes_hybrid`)
//! into a deterministic block loop. Two honest nodes that finalize the same blocks hold
//! byte-identical ledgers — that is the convergence property the 2-node harness asserts.
//!
//! The block shape (a commit-reveal batch ordered by a consensus-sourced shuffle) is
//! derived from VibeSwap's CommitRevealAuction; the per-contributor PoM attribution it
//! settles is the same value/flow surface PsiNet's CRPC scores pairwise. The matrix that
//! governs HOW value is measured is carried as a genesis [`Constitution`]: physics-anchored
//! meta-rules near-immutable, the dimension SET verifier-gated-extensible, the WEIGHTS
//! governance-bounded (ROADMAP 2026-06-16 (c) — the completeness/weights cleavage).

use crate::commit_order::{canonical_order, is_canonical_order, Committed};
use crate::consensus::{Mix, Validator, NCI, TWO_THIRDS_BPS};
use crate::smt::{Hash, NoveltyIndex};
use crate::{coverage, tokens, Cell, Script};
use std::collections::{HashMap, HashSet};

// ============ Constitution — how value is measured (the amendment frame) ============

/// Genesis-fixed parameters governing the measurement and its finalization. The
/// value-dimension matrix is governed in THREE layers (ROADMAP 2026-06-16 (c)):
///   - **physics** (near-immutable): value anchors in realized downstream flow; the
///     noise floor holds. Encoded by the gate the runtime calls, not by a tunable here.
///   - **constitutional**: the amendment rules — a dimension is admitted only if it
///     predicts realized downstream value (verifier-gated), weights stay bounded.
///   - **governance**: weights within the bounded set, fluid.
/// v1 carries only the finalization frame; the dimension-matrix amendment rules are the
/// next build (`pending`: a constitutional cell whose transitions obey the verifier gate).
#[derive(Clone, Debug)]
pub struct Constitution {
    /// PoM-weighted finalization mix (NCI as-built: 10/30/60 PoW/PoS/PoM).
    pub mix: Mix,
    /// finalization supermajority, BPS.
    pub threshold_bps: u64,
    /// minimum live weight that must participate, as BPS of total base weight.
    pub quorum_floor_bps: u64,
    /// liveness horizon for franchise decay (0 = no decay).
    pub horizon: u64,
    /// NCI as-built decays PoW+PoM only; `true` decays PoS too (the symmetric fix).
    pub decay_pos: bool,
    /// near-duplicate similarity floor for the PoM / attribution gate, Q16.16. A cell whose
    /// coverage overlap with earlier-committed coverage exceeds this fraction earns 0 novelty —
    /// the paraphrase-padding-ring defense (loop 3). Conservative default 0.95 cuts only
    /// near-identical cells; honest novel work (low overlap) is untouched. Lives here because it
    /// governs HOW value is measured (the measurement-amendment frame).
    pub theta_sim_q16: u64,
    /// Vesting window `W` (DESIGN-vesting-W §2.2, D1/D2) in cumulative-work units ([`Ledger::now`]).
    /// A finalized cell contributes ZERO finality-safety PoM weight until it has aged past `W`
    /// (cliff: cleared iff `finalized_at ≤ now − W`); a younger cell still earns reward/influence
    /// via the full attribution map, it just cannot vote its OWN finalization. `W` buys a dispute
    /// window: gamed value must survive `W` of challenge exposure before it clears into usable
    /// finality weight (the moat's stand-in at launch). Governed constant — NOT a controller output
    /// (a window that reacts to participation is reflexively gameable). Anchored to (≥) the dispute
    /// window (`dispute::Params.window`, one dispute clock). Default `0` ⇒ every finalized cell is
    /// already cleared ⇒ the finality bridge is byte-identical to the full attribution map ⇒ the
    /// feature is INERT until governance sets `W` (mirrors `quorum_floor_bps`/`horizon` defaulting
    /// to 0). Read by [`Node::finality_pom_weight`] (the cleared-score bridge), nowhere else.
    pub vesting_w: u64,
    /// Resource-DoS bound A: the maximum number of pre-consensus proposals a replica
    /// will admit into its local mempool. `Node::submit` rejects admission once the
    /// pool is at this cap, giving a deterministic, economics-independent ceiling on
    /// mempool memory and the downstream per-proposal compute (a flood of cheap,
    /// well-formed-but-worthless cells can no longer exhaust the node). This is a
    /// per-replica LIVENESS/RESOURCE guard, not a SAFETY one — it never enters
    /// `validate`, so it does not change which blocks are valid or final. See
    /// `docs/RESOURCE-DOS-BOUNDING.md` (Bound A); the commit-deposit (Bound B) is
    /// the designed-not-built economic teeth.
    pub max_mempool: usize,
    /// JUL money-layer issuance rate (increment 2 wiring). `apply_transition` reads this to size the
    /// coinbase = `jul::reward_for_work(block_work(b), jul)`. v0 default `JulParams::default()` (1 JUL
    /// per unit of work); governance-BOUNDING it (an amendment GovField) is increment 4.
    pub jul: crate::jul::JulParams,
    /// PoW enforcement (M2a-2). When `true`, `validate_block` requires every block to carry a PoW
    /// seal whose header hash meets its claimed compact target, and `block_work` returns the seal's
    /// DERIVED chainwork ([`noesis_core::pow::work_from_target`]) — making JUL Lever-A live. Default
    /// `false` ⇒ the seal is inert data, `block_work` returns `WORK_PER_BLOCK`, and behavior is
    /// byte-identical to pre-M2 (the additive precedent: `quorum_floor_bps`/`horizon`/`vesting_w` all
    /// default to their inert value). The difficulty RETARGET rule + genesis bits + the work-clock
    /// ceiling are ⚑ M3 (Will-gated), deliberately absent here.
    pub pow_enforced: bool,
    /// The compact PoW target ("nBits") every block's seal must claim under `pow_enforced` (2026-11-18).
    /// Before this, `pow_check` accepted whatever bits the seal named, so a block mined at a trivial
    /// target was valid and `block_work` (JUL issuance, the work clock) was paid on the bits the producer
    /// chose. Now `pow_check` refuses a seal whose bits differ ([`Violation::PowBitsWrong`]). No retarget
    /// is wired (`noesis_core::pow::next_target` and `liveness::liveness_bits` are pure and called from
    /// no consensus path), so every height uses this one value; a retarget would replace the equality in
    /// `pow_check` with a schedule read from the ledger. Set by the chain spec (`ChainSpec::dev`,
    /// `ChainSpec::testnet`). Default `0`, which no seal can meet (`compact_to_target(0)` is `None`): a
    /// chain that enforces PoW must name its bits, and `Node::new` refuses one that does not.
    pub pow_bits: u32,
    /// Bound-B commit-deposit (L5; `docs/RESOURCE-DOS-BOUNDING.md` §Bound B): the minimum JUL escrow (in
    /// base units) a submission must post as a live bonded cell. `0` ⇒ INERT (no bond required, blocks
    /// carry no `bonds`, byte-identical to pre-L5 — the `pow_enforced`/`vesting_w`/`work_clock_ceiling`
    /// precedent). When `> 0` every cell must be bonded; a bond is refunded iff its cell banks novelty
    /// and burned iff it scores zero, so a K-DUPLICATE flood costs `K · submission_deposit`. Varied
    /// valueless content banks novelty and is refunded: open gap, pinned by
    /// `tests/submission_deposit.rs::varied_junk_is_refunded_today_open_gap` (designed fix: refund on
    /// realized use).
    /// ⚑ ACTIVATION IS A GOVERNANCE ACT ON A LIVE CHAIN, never a genesis default: a bond requires
    /// circulating JUL (a coinbase must have paid a submitter first), so a genesis with `> 0` and zero
    /// seeded JUL cannot produce a non-empty block. It also requires `control_binding` (the
    /// lock-sig layer) — a forfeiture burns the bonded cell, so spends must be owner-authorized first
    /// (`Node::new` asserts both). The value is Will/governance-gated, like `delta`.
    pub submission_deposit: u128,
    /// The N-way JUL issuance split (inc-M3-3, the L-INFRA carve-out). Each `(recipient, bps)` carves a
    /// slice `= reward · bps / 10_000` from the ONE constructed coinbase reward and mints it to
    /// `recipient` as a coinbase SLICE cell ([`crate::jul::coinbase_slice_id`]); the producer
    /// (`block.coinbase`) takes the REMAINDER — so the coinbase stays the structurally-unique inflation
    /// channel and issuance is conserved by construction (Σ slices + producer == reward, even if the bps
    /// are misconfigured to sum past 10_000: each slice is capped at the remaining balance, so it can
    /// starve the producer but NEVER over-mint). Default EMPTY ⇒ the producer takes 100% ⇒ byte-identical
    /// to pre-M3 (the inert-default precedent of `pow_enforced`/`vesting_w`). A governable list,
    /// extensible to a new recipient with no consensus-breaking reopen (the L-INFRA anti-retrofit
    /// requirement). This ships the routing MECHANISM; the per-recipient SEMANTICS (a plain lock vs a
    /// PoM-routed infra payout) is the open ⚑/🔬 seam — deferred config, not decided here.
    pub coinbase_split: Vec<(Script, u16)>,
    /// Work-clock ceiling (inc-M3-2, DESIGN-M3 §5) — the max per-block advance of the cumulative-work
    /// clock ([`Ledger::now`]). `now()` is the single clock every temporal mechanism reads, and the
    /// finality frontier = `now() − vesting_w`. Without a ceiling, ONE validly-mined enormous-difficulty
    /// block could jump `now()` past the `finalized_at` stamp of EVERY pending PoM cell at once, maturing
    /// them through the vesting cliff and collapsing the dispute-during-`W` window (an L2 safety property).
    /// The clock advance is clamped to `block_work(b).min(work_clock_ceiling)`; the coinbase REWARD is paid
    /// on the UNCLAMPED `block_work` (clamping reward would under-pay proven energy and install a soft
    /// emission cap — see §5). So a hard block still earns full JUL, it just cannot fast-forward the clock.
    /// Clamp, never REJECT (a hard block is honest work; rejecting on excess difficulty is a censorship
    /// knob). Default `u64::MAX` ⇒ `min` is a no-op ⇒ byte-identical (the inert-default precedent). A finite
    /// ceiling is a genesis-admission PRECONDITION of `pow_enforced` and of `vesting_w > 0` (enforced in
    /// [`Node::new`]) — an infinite ceiling under either ships the vesting-collapse attack live. The value
    /// (recommended `K · expected_work_at_current_bits`, jointly calibrated with `vesting_w`) is ⚑ M3 and
    /// deferred to the Phase-2 retarget controller; this ships the MECHANISM + the gate.
    pub work_clock_ceiling: u64,
    /// Clock enforcement (inc-CLK-2). When `true`, `validate_block` requires every block to carry a
    /// `timestamp` that is monotone NON-DECREASING (`≥`) over the previous block's
    /// ([`Ledger::last_timestamp`]) — the deterministic, replay-safe ordering rule that makes the
    /// committee-attested wall-clock a
    /// consensus input (`docs/DESIGN-committee-attested-clock.md`), and the `timestamp` is bound into
    /// [`header_digest`] so a solved PoW seal cannot be replayed onto a block with an altered time.
    /// Default `false` ⇒ the timestamp is inert additive data (the inc-CLK-1 state), monotonicity is
    /// not checked, and behaviour is byte-identical to pre-CLK-2 (the additive precedent:
    /// `pow_enforced`/`vesting_w`/`submission_deposit` all default to their inert value).
    ///
    /// GENESIS-ADMISSION PRECONDITION: `clock_enforced ⇒ pow_enforced` (asserted in [`Node::new`]).
    /// The timestamp's anti-malleability rests on the PoW COMMITTING [`header_digest`]; enforcing a
    /// live ordering rule on a field nothing binds is the exact weaponizable shape the inc-CLK-1
    /// Council flagged. So the clock rule never ships ahead of the seal that makes the field tamper-
    /// evident.
    ///
    /// SCOPE (deliberate role-separation — `docs/research/role-separation-as-design-law.md`): only the
    /// PAST-direction bound (strict monotonicity) is enforced here, because it is deterministic and
    /// replay-safe. The FORWARD-direction bound ("not too far in my future") is NODE-LOCAL and
    /// non-deterministic — it lives in [`Node::admits`] against each node's own live clock, NEVER in
    /// this replay path (a joiner replaying old blocks must accept timestamps far outside its live
    /// tolerance). This is Bitcoin's median-time-past / future-time split. The two ship together (the
    /// monotonicity rule + the admission bound its never-halt safety depends on — the interdependent-
    /// enforcement lesson) so a `u64::MAX`-timestamp block that would brick the channel is rejected at
    /// production by admission and thus never enters the canonical chain replay trusts.
    pub clock_enforced: bool,
    /// Missed-finality-vote decay, grace (the inactivity-leak analog; [`finality::VoteLeak`],
    /// `SECURITY.md` section 5). Consecutive finality rounds that may end without a finalized checkpoint
    /// before non-voters start losing finality weight. Read only when `leak_horizon > 0`. The value
    /// is calibration, Will/governance-gated; `0` means the leak starts on the first stalled round.
    pub leak_grace: u64,
    /// Missed-finality-vote decay, horizon: the net missed stalled rounds over which a non-voter's
    /// finality weight on the 2/3 bar (never the per-dimension floor) fades linearly from 1 to 0, the
    /// shape of `horizon`. It closes the case heartbeat decay misses: a validator that stays online
    /// but withholds its vote, stalling finality on the 2/3 bar. Decays the vote, never the stake,
    /// the credit, or the attribution record. Default `0` means INERT: [`Node::checkpoint_round`]
    /// is exactly [`Node::checkpoint_finalizes`] and writes no state (the `horizon`/`vesting_w`
    /// precedent).
    pub leak_horizon: u64,
    /// The genesis rule (Will 2026-11-17: "I just didn't want to take any money from genesis"). When
    /// true, the chain's FIRST contribution cell earns no standing, in both the ledger attribution
    /// (`Ledger::pom`) and finality weight ([`Node::finality_pom_weight`]). Keyed on that cell's id, not
    /// its position, because the finality path scores a cleared subset. Only standing is zeroed: the
    /// cell's coverage still counts as already said (a later copy of it scores zero too), and its
    /// measured novelty is untouched (deposit resolution recomputes novelty itself, so a genesis bond
    /// is refunded as before). One cell only: nothing comes before it, so the rule cannot be dodged.
    /// A zero-for-every-root rule could be, since the scoring never reads `parent` and naming any
    /// parent is free. Default `false` means INERT (byte-identical); on in `ChainSpec::testnet()`.
    pub genesis_unscored: bool,
    /// Control binding, the existence-to-control switch of the lock-sig layer (it replaced the
    /// hard-coded `CONTROL_BINDING_ACTIVE = false`, 2026-11-17). When `false`, an EMPTY `auth` on a
    /// spent input (a token-tx input or a Bound-B deposit) authorizes the spend: existence stands in
    /// for control. When `true`, every spent input must present a valid Lamport signature by its
    /// owner key (`lock.args`) over the tx digest, so only the key holder can move a cell. A PRESENTED
    /// auth is verified for real either way ([`TokenTx::spend_is_authorized`]). Contribution cells and
    /// the coinbase are not spends and never read this. Default `false` (dev, and every spec but the
    /// testnet); on in `ChainSpec::testnet()`. This is the node's switch only: the four on-VM binding
    /// switches in `onchain/*` (and the on-VM lock script's `CONTROL_ENFORCED`) stay off.
    pub control_binding: bool,
    /// The network this rulebook belongs to (2026-11-18). Every block carries a chain id
    /// ([`Block::chain_id`]), [`header_digest`] binds it, and [`validate_block`] refuses a block whose
    /// id differs ([`Violation::WrongChain`]), so a block made for one network is invalid on every
    /// other, and editing its id changes the digest the PoW seal was mined over. Checked whether or not
    /// PoW is enforced. Set by the chain spec (dev `0xde0`, testnet `0x7e57`). Default `0`, which
    /// [`Block::assemble`] also uses, so blocks built and checked against the default rulebook (most
    /// unit tests) are unchanged.
    pub chain_id: u64,
    /// Identity keys (wallet decisions A1 and A7, 2026-11-18; [`crate::identity_key`]). When `true` a
    /// block may carry identity-key txs: a rotation to a new hot key (signed by the hot key), a recovery
    /// request (signed by the cold key), a cancel of either (the cold key cancels a rotation, the hot key
    /// a recovery while the identity is not frozen), and a freeze or unfreeze (the cold key); and a
    /// contribution by an identity with a key record must carry its current key's label and is refused
    /// while the identity is frozen. Default `false`: every identity-key tx is refused and nothing else
    /// changes (byte-identical). On in `ChainSpec::dev()` and `ChainSpec::testnet()`.
    pub key_rotation: bool,
    /// The key-change time lock, in blocks, for both kinds of key change: a rotation or a recovery
    /// request carried by block `h` takes effect at block `h + key_change_delay_blocks + 1`, so the other
    /// key has exactly this many blocks to cancel it (the cold key a rotation; the hot key a recovery,
    /// unless the identity is frozen). One delay for both because the window is the same thing in both
    /// directions: the time the other key's holder has to notice and object. Read only when
    /// `key_rotation` is on; [`Node::new`] refuses `0` there (no cancel window). Testnet 100
    /// (`ChainSpec::testnet`, reasons there). Counted in blocks, which the testnet makes on demand, so it
    /// bounds chain activity, not wall-clock time.
    pub key_change_delay_blocks: u64,
    /// When `true`, every block must carry the fingerprint of this rulebook ([`Block::rules_hash`]) and of
    /// the results it builds on ([`Block::prev_state_hash`]), and [`validate_block`] refuses one that
    /// differs from this node's own ([`crate::fingerprint`], 2026-12-30). Before it, two nodes on other
    /// settings shared every block and held different scores with no error. Default `false`: a block must
    /// carry neither, and its header digest is unchanged. On in `ChainSpec::dev()` and `ChainSpec::testnet()`.
    pub fingerprints: bool,
    /// What the chain starts with ([`crate::fingerprint::genesis_hash`]): the validators, who decide what is
    /// final, and the cells at block zero. Set by `ChainSpec::genesis_node` from what the node really uses, never
    /// by hand; zeros in a bare spec. So check blocks against a node's rulebook (`node.constitution`), not
    /// `spec.constitution`, which would refuse every block of its own chain.
    pub genesis_hash: [u8; 32],
}

impl Default for Constitution {
    fn default() -> Self {
        Constitution {
            mix: NCI,
            threshold_bps: TWO_THIRDS_BPS,
            quorum_floor_bps: 0,
            horizon: 0,
            decay_pos: false,
            theta_sim_q16: 62259, // floor(0.95 · 2^16); cuts near copies, and most honest late writing too (SECURITY.md §1)
            vesting_w: 0,         // inert: every finalized cell already cleared ⇒ full attribution
            max_mempool: 10_000,  // resource-DoS bound A: per-replica mempool admission cap
            jul: crate::jul::JulParams::default(), // 1 JUL per unit of work (v0 unit-definition)
            pow_enforced: false,  // inert: block_work == WORK_PER_BLOCK ⇒ byte-identical to pre-M2
            pow_bits: 0,          // read only under pow_enforced; 0 meets no seal (Node::new refuses it there)
            coinbase_split: Vec::new(), // inert: producer takes 100% ⇒ byte-identical to pre-M3
            work_clock_ceiling: u64::MAX, // inert: min(block_work, MAX) == block_work ⇒ byte-identical
            submission_deposit: 0, // inert: no bond required ⇒ blocks carry no bonds ⇒ byte-identical (Bound B)
            clock_enforced: false, // inert: timestamp is inert additive data ⇒ byte-identical to pre-CLK-2
            leak_grace: 0,         // read only when leak_horizon > 0
            leak_horizon: 0,       // inert: no missed-vote decay, so checkpoint_round == checkpoint_finalizes
            genesis_unscored: false, // inert: the first cell scores like any other ⇒ byte-identical
            control_binding: false,  // inert: an empty auth authorizes a spend ⇒ byte-identical
            chain_id: 0,             // the id `Block::assemble` stamps, so default-rulebook blocks match
            key_rotation: false,     // inert: identity-key txs refused ⇒ byte-identical
            key_change_delay_blocks: 0, // read only when key_rotation is on
            fingerprints: false,     // inert: blocks carry no fingerprints ⇒ byte-identical
            genesis_hash: [0; 32],   // set by ChainSpec::genesis_node
        }
    }
}

// ============ Ledger — the replicated state ============

/// The replicated state: finalized cells in canonical commit order, the novelty index
/// over their coverage, the PoM standing each contributor has earned, and the height.
/// Two honest nodes applying the same finalized blocks hold equal [`Ledger::state_digest`].
///
/// `Clone` is load-bearing for the reorgeable tip (`crate::reorg`, DESIGN-multi-producer-nakamoto):
/// a finality snapshot is a FULL clone, so a reorg restores every finalized-state field structurally
/// (§3.4 — standing + novelty roll back with the chain, guaranteed by cloning the whole state rather
/// than hand-maintained per-field undo). All fields are already owned + cloneable.
#[derive(Clone)]
pub struct Ledger {
    /// finalized cells, globally canonical (height ascending, then in-block shuffle slot).
    pub cells: Vec<Cell>,
    /// sparse-Merkle novelty index over inserted coverage shingles.
    pub index: NoveltyIndex,
    /// attribution output: PoM per soulbound contributor (`type_script.args`).
    pub pom: HashMap<Vec<u8>, u64>,
    /// height of the last finalized block.
    pub height: u64,
    /// cumulative-work clock — the canonical `now` for every time-denominated mechanism
    /// (franchise decay / `horizon`, and forward: vesting `W`, dispute windows, the interval
    /// controller). Monotone non-decreasing, advanced by [`block_work`] as each block finalizes.
    /// PRE-POW per-block work is the constant [`WORK_PER_BLOCK`], so the clock degrades EXACTLY to
    /// a height-clock (`work == height`); the interface already carries per-block work, so real
    /// mined difficulty folds in with no change to any call site. Replica-deterministic: two nodes
    /// finalizing the same blocks read the same clock (folded into [`Ledger::state_digest`]).
    pub work: u64,
    /// finalized TOKEN cells — the value UTXO set, kept SEPARATE from `cells` so value movement
    /// never touches the novelty index or PoM attribution (both fold over `cells` only, so they
    /// stay token-blind). Token-tx input existence resolves HERE; [`Node::apply`] retires consumed
    /// inputs from and appends produced outputs to this set, enabling multi-hop token flow while
    /// preserving cross-block single-use. Issuance authority cells are seeded into it.
    pub token_cells: Vec<Cell>,
    /// Identities ([`token_cell_identity`]) of every token cell ever retired: spent by a token tx, or
    /// burned as a forfeited bond (2026-12-21). A tx output may not recreate one, or the spent cell's old
    /// signature would authorize a spend of the new cell (a replay). 32 bytes per retired cell, never
    /// pruned: that growth is the rule's cost. Written only by [`apply_transition`]. Excluded from
    /// [`Ledger::state_digest`] like `finalized_at`: a pure fold over the replayed blocks.
    pub spent_token_cells: SpentCells,
    /// Phase-1 vesting index: the cumulative-work time ([`Ledger::now`]) at which each cell was
    /// finalized, keyed by `cell.id`. The clearing rule (a cell is *cleared* at `now` iff
    /// `finalized_at ≤ now − W`) reads this; a younger cell is *pending* — it still earns
    /// reward/influence but contributes ZERO finality-safety weight (DESIGN-vesting-W §2.1–2.2).
    /// Populated in [`Node::apply`] as each cell enters (first finalization wins). Replica-
    /// deterministic (same blocks + order ⇒ same map) and fully derivable from history, so it is
    /// DELIBERATELY excluded from [`Ledger::state_digest`] — additive + non-consensus-affecting
    /// until the cleared-score bridge (Phase 2) reads it.
    pub finalized_at: HashMap<u64, u64>,
    /// Phase-3 dispute-during-`W` index (DESIGN-vesting-W §2.4): cell ids removed from FUTURE
    /// finality-PoM weight by a LANDED refutation — a dispute whose settlement actually canceled
    /// unvested value. Keyed by `cell.id` (the same id space as `finalized_at` and the dispute
    /// layer's `Challenge.target`). [`Node::finality_pom_weight`] filters these out as a SECOND gate
    /// beside the vesting cliff, so a cell gamed-in and refuted while still PENDING never ages into
    /// finality weight. FORWARD-ONLY: past finalized checkpoints are never recomputed — a refutation
    /// only strips the bad cell from finality decisions going forward. Written by
    /// [`Node::record_refutation`].
    ///
    /// Also excluded from [`Ledger::state_digest`], but for a DIFFERENT reason than `finalized_at`:
    /// `finalized_at` is derivable from block replay, whereas refutations are NOT yet block-embedded,
    /// so `refuted` is populated out-of-band and is not history-derivable until dispute resolutions
    /// enter the replayable block/Op stream (the deploy-coupled step, designed-not-built). Until that
    /// lands, two replicas converge on `refuted` only if fed the same refutations — this build is the
    /// reference mechanism + its forward-only exclusion property, NOT cross-replica determinism.
    pub refuted: HashSet<u64>,
    /// Cumulative JUL issued via block coinbases (increment 2). Monotone; the ONLY writer is
    /// `apply_transition`'s coinbase mint. DELIBERATELY excluded from [`Ledger::state_digest`] (the
    /// `finalized_at` precedent): a pure fold over the replayed blocks' coinbase amounts —
    /// history-derivable and replica-deterministic — so re-hashing it adds only tuple churn with no
    /// divergence-detection power (a supply divergence implies a `token_ids`/`work` divergence the
    /// digest already catches). Conservation (`jul_supply == Σ live JUL + burns`) is proven by test.
    pub jul_supply: crate::jul::JulSupply,
    /// The previous block's committee-attested `timestamp` (inc-CLK-2) — the monotonicity baseline the
    /// clock rule reads: under `Constitution.clock_enforced`, a block's `timestamp` must be `≥` this
    /// (non-decreasing; equality allowed for same-tick blocks). Updated by [`apply_transition`] to each
    /// block's timestamp as it finalizes (a block with no timestamp leaves it unchanged). `0` until the
    /// first timestamped block. Monotone non-decreasing under enforcement.
    ///
    /// DELIBERATELY excluded from [`Ledger::state_digest`] (the `jul_supply`/`finalized_at` precedent):
    /// it is a pure fold over the replayed blocks' timestamps (= the last one), history-derivable and
    /// replica-deterministic, so re-hashing it adds only churn — a `last_timestamp` divergence implies a
    /// block-`timestamp` divergence, which under `clock_enforced` is header-bound and PoW-committed, so
    /// the seal/`work` the digest already covers catches it.
    pub last_timestamp: u64,
}

/// The identities of retired token cells ([`Ledger::spent_token_cells`]).
pub type SpentCells = HashSet<[u8; 32]>;

/// 32-byte identity of a token cell over `(id, lock, type_script, data)`: the tuple
/// [`TokenTx::is_valid_in_ledger`] resolves existence on and [`TokenTx::digest`] signs. `parent` and
/// `timestamp` are left out for that reason: a cell differing only there would accept the same signature.
/// The full hash, not the 64-bit `id`: ids are chosen by the payer, and 64 bits can be ground to collide.
pub fn token_cell_identity(c: &Cell) -> [u8; 32] {
    use noesis_core::pow::{hash, put};
    let mut buf: Vec<u8> = Vec::new();
    buf.extend_from_slice(b"noesis-token-cell-identity-v1");
    buf.extend_from_slice(&c.id.to_le_bytes());
    buf.extend_from_slice(&c.lock.code_hash);
    put(&mut buf, &c.lock.args);
    buf.extend_from_slice(&c.type_script.code_hash);
    put(&mut buf, &c.type_script.args);
    put(&mut buf, &c.data);
    hash(&buf)
}

/// Comparable digest of a replica's state (see [`Ledger::state_digest`]): finalized cell-id
/// sequence, novelty-index root, sorted PoM attribution, token-cell id sequence, and the
/// cumulative-work clock. Two honest replicas that finalized the same blocks hold equal digests.
type StateDigest = (Vec<u64>, Hash, Vec<(Vec<u8>, u64)>, Vec<u64>, u64);

impl Ledger {
    pub fn new() -> Self {
        Ledger {
            cells: Vec::new(),
            index: NoveltyIndex::new(),
            pom: HashMap::new(),
            height: 0,
            work: 0,
            token_cells: Vec::new(),
            spent_token_cells: SpentCells::new(),
            finalized_at: HashMap::new(),
            refuted: HashSet::new(),
            jul_supply: crate::jul::JulSupply::new(),
            last_timestamp: 0,
        }
    }

    /// Compact, comparable digest of replica state for convergence checks: the finalized
    /// cell-id sequence, the novelty-index root, the sorted PoM attribution map, the finalized
    /// token-cell id sequence (deterministic apply order ⇒ replicas converge on token state too,
    /// not just attribution), and the cumulative-work clock (so a replica that diverged on the
    /// `now` base is caught by the SAME convergence check the 2-node / gaming harnesses run).
    pub fn state_digest(&self) -> StateDigest {
        let ids: Vec<u64> = self.cells.iter().map(|c| c.id).collect();
        let mut pom: Vec<(Vec<u8>, u64)> = self.pom.iter().map(|(k, v)| (k.clone(), *v)).collect();
        pom.sort();
        let token_ids: Vec<u64> = self.token_cells.iter().map(|c| c.id).collect();
        (ids, self.index.root(), pom, token_ids, self.work)
    }

    /// Read the cumulative-work clock — the canonical `now`. Every time-denominated mechanism
    /// (franchise decay, and forward vesting `W` / dispute windows / the interval controller)
    /// measures elapsed time against THIS, not block-height or wall-clock. Monotone;
    /// replica-deterministic. Pre-PoW `now() == height`.
    pub fn now(&self) -> u64 {
        self.work
    }
}

impl Default for Ledger {
    fn default() -> Self {
        Self::new()
    }
}

// ============ Token transactions — value movement gated at the block level ============

/// Which ERC analog a [`TokenTx`] settles under (its `type_script.code_hash` standard).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenStandard {
    /// ERC-20 / sUDT — fungible supply conservation, issuer-only mint.
    Fungible,
    /// ERC-721 — id-set preservation, issuer-only new ids, no duplicates.
    Nft,
    /// ERC-1155 — per-sub-id independent conservation.
    Multi,
    /// ERC-5484 "IssuerOnly" — soulbound identities: holder fixed in the cell, only the issuer mints,
    /// re-tiers or burns ([`tokens::soulbound`]). Tag 3 (`standard as u8`, the wire tag, the on-VM map).
    Soulbound,
    /// An identity's key record: a rotation, a recovery request, a cancel of either, a freeze or an
    /// unfreeze ([`crate::identity_key`], wallet decisions A1 and A7). Tag 4 (`standard as u8` and the wire tag).
    /// Not a value movement: checked only by the block rule `identity_key::check_block`, which needs the
    /// block height, and refused by every other path ([`TokenTx::is_valid_in_ledger`]). No on-VM script
    /// knows it (the lock script's `standard_of` refuses its code hash): reference node only.
    IdentityKey,
}

/// A token value-movement carried inside a block: consume `inputs`, produce `outputs`,
/// under one token's standard and identity (`args` = the issuer). Validity is a PURE function
/// of the tx (no oracle; the airgap is closed structurally — see the `tokens` module), and the
/// runtime calls it at the block gate so a non-conserving movement can never finalize.
///
/// NOTE the mint authority is NOT a field. An earlier shape carried a `minter: Vec<u8>`, but a
/// producer-asserted minter is self-assertion, not a check: an attacker mints any token by naming
/// itself the issuer. The minter is therefore DERIVED from the consumed inputs (see [`is_valid`]),
/// the 8th site of `[P·dont-let-attacker-choose-critical-input]`. Validation only in v1; spending
/// the inputs / persisting the outputs into a token ledger is the deploy-coupled full-tx pipeline.
#[derive(Clone)]
pub struct TokenTx {
    pub standard: TokenStandard,
    pub code_hash: [u8; 32],
    pub args: Vec<u8>,
    pub inputs: Vec<Cell>,
    pub outputs: Vec<Cell>,
    /// Per-input authorization, positionally aligned with `inputs`: `auths[i]` is the spend proof for
    /// `inputs[i]`. At deploy each is a signature over [`Self::digest`] by that input's owner key
    /// (`lock.args`); pre-deploy it is the empty sentinel. Carried ON the tx (not a validate-time
    /// param) because the signature is committed content every validator must re-check identically.
    /// A SHORT/EMPTY `auths` treats the missing entries as the empty sentinel ⇒ inert (existing flows
    /// unchanged). See [`Self::spend_is_authorized`].
    pub auths: Vec<Vec<u8>>,
}

impl TokenTx {
    /// Does this movement satisfy its standard's conservation (and mint-authority) rule?
    /// Single-sourced from the `tokens` reference analogs — the same functions the on-VM
    /// type-script port mirrors, so the block gate and the chain agree by construction.
    ///
    /// The mint authority is DERIVED, never self-declared: a mint is authorized iff the issuer
    /// SPENDS an authority cell it controls — an input of this token (same type-script identity)
    /// whose current owner (`lock.args`) is the issuer (`args`). An attacker that names itself the
    /// issuer but controls no such input gets a minter that cannot match, so any supply increase /
    /// new id is rejected; conserving transfers and burns are unaffected. Pre-deploy `lock.args`
    /// stands in for the verified owner — binding it to a checked signature is the lock-sig layer.
    pub fn is_valid(&self) -> bool {
        // a token with no issuer identity is not well-formed (also makes the non-issuer minter
        // sentinel below sound: a non-empty issuer can never equal the empty slice).
        if self.args.is_empty() {
            return false;
        }
        // IDENTITY-KEY CONFINEMENT (2026-11-18): an identity's key cell moves only in an identity-key tx,
        // and no value path takes one: its rule is `identity_key::check_block` (it needs the block
        // height), so every caller of this function refuses it, and no other tx may carry a key cell.
        let ik = crate::identity_key::CODE_HASH;
        if self.standard == TokenStandard::IdentityKey
            || self.code_hash == ik
            || self.inputs.iter().chain(&self.outputs).any(|c| c.type_script.code_hash == ik)
        {
            return false;
        }
        // SOULBOUND CONFINEMENT: a soulbound cell moves only under its own rule, and a soulbound tx
        // carries only its own collection. The match below checks the DECLARED token alone and
        // `apply_transition` persists every output, so without this a tx declared as another token
        // could mint, re-holder or burn soulbound cells unchecked (the JUL smuggling shape, closed
        // here by the cells' real code hash). Additive: no cell carried this code hash before.
        let sb = tokens::soulbound::CODE_HASH;
        let declared_sb = self.standard == TokenStandard::Soulbound;
        if declared_sb && self.code_hash != sb {
            return false;
        }
        // TOKEN CONFINEMENT (every standard, 2026-11-17): the same hole for any third token. A cell of
        // another token would be persisted without its own rule ever running (on chain, each type
        // script validates its own group; this reference gate checks only the declared one), so a USD
        // transfer could mint EUR from nothing. A non-soulbound tx may carry only the declared token's
        // cells, plus JUL cells, which the JUL rule in `txs_conserve_and_single_use` keys on directly.
        let declared = |c: &Cell| c.type_script.code_hash == self.code_hash && c.type_script.args == self.args;
        let confined = self.inputs.iter().chain(&self.outputs).all(|c| {
            let is_sb = c.type_script.code_hash == sb;
            if declared_sb {
                is_sb && c.type_script.args == self.args
            } else {
                !is_sb && (declared(c) || crate::jul::is_jul(c))
            }
        });
        if !confined {
            return false;
        }
        let issuer_controls_authority_input = self.inputs.iter().any(|c| {
            c.type_script.code_hash == self.code_hash
                && c.type_script.args == self.args
                && c.lock.args == self.args
        });
        let minter: &[u8] = if issuer_controls_authority_input {
            &self.args
        } else {
            &[]
        };
        match self.standard {
            TokenStandard::Fungible => tokens::fungible::mint_or_conserve(
                &self.inputs,
                &self.outputs,
                &self.code_hash,
                &self.args,
                minter,
            ),
            TokenStandard::Nft => tokens::nft::mint_or_conserve(
                &self.inputs,
                &self.outputs,
                &self.code_hash,
                &self.args,
                minter,
            ),
            // the starter multi analog has no issuer-mint path ⇒ pure conservation only.
            TokenStandard::Multi => {
                tokens::multi::conserves(&self.inputs, &self.outputs, &self.code_hash, &self.args)
            }
            // issuer authority is the collection's linear authority cell, not `minter` (see the module).
            TokenStandard::Soulbound => {
                tokens::soulbound::valid(&self.inputs, &self.outputs, &self.code_hash, &self.args)
            }
            // refused above: not a value movement (`identity_key::check_block` is its rule)
            TokenStandard::IdentityKey => false,
        }
    }

    /// Ledger-aware validity: the pure [`is_valid`](Self::is_valid) rule AND a check that every
    /// consumed input actually EXISTS as a live finalized cell. This closes the input-authenticity
    /// residual the (f)/(g) derived-minter fix named: `is_valid` derives mint authority from a
    /// consumed authority input, but on its own it cannot tell a real authority cell from one an
    /// attacker FABRICATED (right shape, `lock.args` == issuer) and dropped into `inputs`. Requiring
    /// each input to match a cell in the live set by identity (id + lock + type_script) means a
    /// fabricated cell — never finalized into the ledger — can never enter `inputs`, so the
    /// fabrication path to a mint is gone. The same existence requirement also stops a conserving
    /// transfer from spending phantom inputs (conjuring balance out of fake cells).
    ///
    /// HONEST SCOPE (reference layer): this proves EXISTENCE, not yet CONTROL or single-use. Binding
    /// the spend to a checked lock-signature (the owner actually authorized it) and removing the
    /// consumed cell so it cannot be spent twice are the deploy-coupled lock-sig + UTXO-retirement
    /// layers — the same "structure now, crypto-enforcement at deploy" boundary as the index-dep and
    /// header-`now` bindings. `lock` equality here stands in for the verified owner.
    /// AMOUNT BINDING (closes the value-forgery hole a critical-qa pass found): the input must
    /// match the finalized cell on `data` TOO, not just `(id, lock, type_script)`. `data` carries
    /// the fungible amount / NFT id, and `is_valid`'s conservation trusts the PRODUCER-supplied
    /// input amount. Without binding `data`, an attacker controlling ONE live cell of identity
    /// `(id, lock, type_script)` could present an input with that identity but an INFLATED amount
    /// and conserve the lie into a finalized block (spend 1000 while owning 6). Binding `data`
    /// forces every consumed input to equal a real finalized cell byte-for-byte, so the amount can
    /// no longer be forged. (Spending ANOTHER owner's real cell is the separate, still-open lock-sig
    /// gap above — orthogonal to amount forgery.)
    ///
    /// `control_binding` is the chain's [`Constitution::control_binding`]: whether an EMPTY auth still
    /// authorizes a spend (off) or every input must carry its owner's signature (on).
    pub fn is_valid_in_ledger(&self, live: &[Cell], control_binding: bool) -> bool {
        let input_is_live = |inp: &Cell| {
            live.iter().any(|c| {
                c.id == inp.id
                    && c.lock == inp.lock
                    && c.type_script == inp.type_script
                    && c.data == inp.data
            })
        };
        if !self.inputs.iter().all(input_is_live) || !self.is_valid() {
            return false;
        }
        // Soulbound: a minted serial must not already be live (the pure rule sees only the tx).
        if self.standard == TokenStandard::Soulbound
            && !tokens::soulbound::serials_fresh(live, &self.inputs, &self.outputs, &self.code_hash, &self.args)
        {
            return false;
        }
        // EXISTENCE→CONTROL: each consumed input must be authorized by its owner, not merely exist.
        // Empty `auth` authorizes only while `control_binding` is off (the inert path, honest empty-auth
        // flows unchanged); a PRESENTED `auth` is verified for real against the input's `lock.args`
        // (post-quantum Lamport). The message is the canonical [`Self::digest`].
        let tx_digest = self.digest();
        self.inputs.iter().enumerate().all(|(i, input)| {
            let auth = self.auths.get(i).map(Vec::as_slice).unwrap_or(&[]);
            Self::spend_is_authorized(input, auth, &tx_digest, control_binding)
        })
    }

    /// Canonical, injective digest of this value-movement — the deterministic bytes a future
    /// lock-signature will cover (`internal/DESIGN-locksig-binding.md`). It is the deploy-independent
    /// prerequisite of the existence→control mile: it earns its place TODAY on two properties, before
    /// any signature exists.
    ///
    /// 1. REPLICA DETERMINISM — every honest node computes the same 32 bytes for the same logical
    ///    movement regardless of `inputs`/`outputs` array order. The signed content is the LOGICAL
    ///    movement, not its presentation; we canonicalize order so a re-presented tx is the same tx.
    /// 2. AUTHORIZATION SURFACE — it commits to exactly what [`Self::is_valid_in_ledger`] +
    ///    [`Self::is_valid`] check, so a signature over it authorizes precisely the movement the
    ///    validator will accept (no more, no less).
    ///
    /// CELL IDENTITY = `(id, lock, type_script, data)` — the SAME tuple `is_valid_in_ledger` keys
    /// existence on (lines above). `parent`/`timestamp` are DELIBERATELY excluded, not overlooked:
    /// the ledger treats two cells equal under that tuple as the same live cell, so the digest must
    /// not distinguish them either — committing to `parent`/`timestamp` would diverge the SIGNED
    /// identity from the VALIDATED identity (token cells carry `parent: None`/`timestamp: 0` anyway).
    ///
    /// INJECTIVITY — every variable-length field is length-prefixed via `put` so there is no
    /// field-boundary ambiguity (`args=[1],data=[2,3]` can never serialize like `args=[1,2],data=[3]`);
    /// fixed-32 hashes are emitted raw. The hasher's personalization is domain-separated from the smt
    /// node hasher so a tx digest can never collide with a novelty-index node hash.
    ///
    /// SINGLE SOURCE ((qq), debt paid): the serializer + tx-domain hasher live in `noesis_core::tx`
    /// (no_std, builds riscv) so the on-VM lock-script type-script recomputes the SAME digest — this
    /// builds borrowed `CellView`s over the tx's cells and delegates. Byte-identical to the prior
    /// in-line form (the digest/signing tests are the regression proof).
    pub(crate) fn digest(&self) -> [u8; 32] {
        fn view(c: &Cell) -> noesis_core::tx::CellView<'_> {
            noesis_core::tx::CellView {
                id: c.id,
                lock_code_hash: &c.lock.code_hash,
                lock_args: &c.lock.args,
                type_code_hash: &c.type_script.code_hash,
                type_args: &c.type_script.args,
                data: &c.data,
            }
        }
        let inputs: Vec<noesis_core::tx::CellView<'_>> = self.inputs.iter().map(view).collect();
        let outputs: Vec<noesis_core::tx::CellView<'_>> = self.outputs.iter().map(view).collect();
        noesis_core::tx::tx_digest(self.standard as u8, &self.code_hash, &self.args, &inputs, &outputs)
    }

    /// Does the presenter of `input` prove CONTROL of it (hold the spending key), as opposed to merely
    /// naming a real cell's identity? This is the existence→control closure: [`Self::is_valid_in_ledger`]
    /// proves a consumed input EXISTS; this proves the spender may move it. `tx_digest` is the canonical
    /// message a future owner-signature covers ([`Self::digest`]); `auth` is that signature, an opaque blob.
    ///
    /// The verifier is now LINKED — a post-quantum, hash-based Lamport one-time signature (see the
    /// [`lamport`] module; Will chose PQ 2026-06-22). A PRESENTED `auth` is verified FOR REAL against
    /// the finalized cell's `lock.args`, closing existence→control cryptographically: a real cell can
    /// be NAMED by anyone, but only the holder of the lock's one-time key can MOVE it.
    ///   - an ABSENT (empty) `auth` is tolerated iff `control_binding` is off (the chain's
    ///     [`Constitution::control_binding`]: off ⇒ existing empty-auth flows unchanged; on, as on the
    ///     testnet, every spend must present a signature), and
    ///   - a PRESENTED (non-empty) `auth` is verified: accepted iff it is a valid Lamport signature
    ///     over `tx_digest` under the input's `lock.args` public-key root, rejected otherwise (a
    ///     garbage blob or a wrong-key/wrong-message signature is not an authorization).
    ///
    /// The owner public key is sourced from the FINALIZED cell's `lock.args`, never producer-asserted
    /// ([P·dont-let-attacker-choose-critical-input]). WIRED into [`Self::is_valid_in_ledger`]: called
    /// once per consumed input with that input's positional `auth`.
    pub(crate) fn spend_is_authorized(input: &Cell, auth: &[u8], tx_digest: &[u8; 32], control_binding: bool) -> bool {
        // Explicit chain setting — never an overloaded sentinel (the QA-port-2 lesson). With binding off
        // a cell may carry no control proof; with it on an empty auth no longer authorizes.
        if auth.is_empty() {
            return !control_binding;
        }
        Self::verify_sig(&input.lock.args, tx_digest, auth)
    }

    /// Post-quantum lock-signature check: the owner key is a 32-byte Lamport public-key root carried
    /// as the finalized cell's `lock.args`. A `lock.args` that is not exactly a 32-byte root cannot
    /// authorize a spend (rejected, never panics on a malformed owner field).
    fn verify_sig(owner_pubkey: &[u8], tx_digest: &[u8; 32], auth: &[u8]) -> bool {
        match <&[u8; 32]>::try_from(owner_pubkey) {
            Ok(root) => lamport::verify(root, tx_digest, auth),
            Err(_) => false,
        }
    }
}

// ============ Block — a commit-reveal batch in canonical order ============

/// The proof-of-work seal on a block (M2 — the work dimension). `bits` is the Bitcoin-style compact
/// target the block was mined against; the VALIDATED work is DERIVED from it via
/// [`noesis_core::pow::work_from_target`], never a producer-asserted work number — the same
/// don't-carry-what-you-can-derive discipline as the constructed coinbase amount and `TokenTx`'s
/// dropped `minter`. `nonce` is the mined solution. **M2a-1 scope: DATA MODEL ONLY** — no consensus
/// path reads this yet. The header commitment + `pow_valid` + the `block_work` wiring are M2a-2
/// (flag-gated on `Constitution.pow_enforced`), where the seal becomes a verified work *proof*.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowSeal {
    pub bits: u32,
    pub nonce: u64,
}

/// A proposed block: cells paired with their consensus-sourced ordering coordinates,
/// already in canonical commit order. Assembly is presentation-independent — no producer
/// can bias which cell lands in which slot (the temporal-order strategyproofness guarantee).
/// A Bound-B commit-deposit (`docs/RESOURCE-DOS-BOUNDING.md` §Bound B): the escrow that attaches a
/// cost to the ACT of submission, refunded iff the bonded cell banks novelty (novel, not necessarily
/// genuine: varied junk is refunded, the pinned open gap) and burned iff it scores zero novelty — the SAME per-cell predicate the attribution gate already computes, so
/// no new judgment/oracle (SubstrateGeometryMatch). Keyed by `for_cell` (not positional) so
/// `Block::assemble`'s canonical permutation can never misalign a bond with the wrong cell.
#[derive(Clone)]
pub struct Bond {
    /// the bonded attribution cell's id (a member of `Block.cells`).
    pub for_cell: u64,
    /// the escrowed JUL cell — must BYTE-MATCH a live `token_cell` on full identity
    /// `(id, lock, type_script, data)`, be real JUL (`is_jul`), and carry `amount ≥ submission_deposit`.
    /// A REAL consumed value cell, never a producer-asserted number ([P·dont-let-attacker-choose-critical-input]).
    pub deposit: Cell,
    /// owner spend proof over the bond (the lock-sig seam, positional like `TokenTx.auths`). Empty =
    /// inert sentinel (authorizes only while `control_binding` is off); a presented auth is verified for
    /// real. Without this, a hostile producer could bond a VICTIM's live JUL cell for junk and burn it.
    pub auth: Vec<u8>,
}

#[derive(Clone)]
pub struct Block {
    /// The network this block was made for (2026-11-18): must equal [`Constitution::chain_id`]
    /// ([`Violation::WrongChain`] otherwise), and it is the first field [`header_digest`] binds, so a
    /// seal mined for one chain does not carry over to another by editing this field. [`Node::propose`]
    /// stamps the node's own chain id; [`Block::assemble`] leaves `0`, the default rulebook's.
    pub chain_id: u64,
    pub height: u64,
    pub cells: Vec<Cell>,
    pub coords: Vec<Committed>,
    /// token value-movements settled by this block; each must conserve (see [`Node::validate`]).
    /// Empty for a pure attribution block — existing blocks are unaffected by the gate.
    pub token_txs: Vec<TokenTx>,
    /// JUL coinbase recipient (increment 2): the lock paid this block's issuance. `None` ⇒ no mint
    /// (all pre-increment-2 blocks ⇒ replay-parity preserved). The AMOUNT is NOT carried — it is
    /// CONSTRUCTED in `apply_transition` as `jul::reward_for_work(block_work(b), params.jul)`, so a
    /// forged amount is unrepresentable. RECIPIENT POLICY (Will-gated): producer-named (Bitcoin-style);
    /// the amount is protocol-fixed, so recipient choice can only direct the subsidy, never enlarge it.
    pub coinbase: Option<Script>,
    /// PoW seal (M2 — the work dimension). `None` ⇒ no work claimed (every pre-M2 block ⇒
    /// replay-parity preserved, exactly like `coinbase: None`). M2a-1: additive data model only, no
    /// consensus path reads it. Under enforcement (M2a-2) the mined difficulty flows from here into
    /// `block_work` (issuance + the monotone work-clock), after `validate_block` proves the seal.
    pub pow: Option<PowSeal>,
    /// Committee-attested wall-clock time (inc-CLK-1; `docs/DESIGN-committee-attested-clock.md`). The
    /// PHYSICAL clock the difficulty retarget will read (distinct from the cumulative-work clock the
    /// chain owns). `None` ⇒ no time claimed (every pre-CLK block ⇒ replay-parity preserved, exactly
    /// like `pow`/`coinbase: None`). INERT ADDITIVE DATA MODEL (the M2a-1 precedent): inc-CLK-1 carries
    /// the field on the wire and ships the pure validation SEMANTICS ([`timestamp_admissible`] +
    /// `wallclock::advances_monotonically`) as tested helpers, but NO consensus path reads or enforces
    /// it yet — never folded into `state_digest`, never gates `validate_block`. The ENFORCEMENT bundle
    /// (deterministic monotonicity rule + the node-local admission INGRESS that bounds its magnitude +
    /// the header binding + the `observed_elapsed → next_target` activation) ships as ONE coherent unit
    /// in inc-CLK-2 with the ⚑ numbers — never a live ordering rule without its magnitude guard (the
    /// Council caught that asymmetry: monotonicity's safety DEPENDS on the tolerance bound, so the two
    /// are interdependent and must land together — [[role-conflation-is-the-bottleneck]] inverted).
    pub timestamp: Option<u64>,
    /// Bound-B commit-deposits, one per bonded cell (`docs/RESOURCE-DOS-BOUNDING.md` §Bound B). Empty on
    /// every pre-Bound-B block AND whenever `Constitution.submission_deposit == 0` ⇒ replay-parity
    /// preserved (the `token_txs`/`coinbase`/`pow` additive precedent). When the deposit is active each
    /// cell must be bonded; on apply a bond is REFUNDED (left live, untouched) iff its cell scores
    /// novelty and BURNED (retired, no re-output) iff it scores zero — conservation by construction.
    pub bonds: Vec<Bond>,
    /// Sub-block absorption commitment (slice-2c; `node/src/subblock.rs`, `docs/research/sub-block-security.md`).
    /// The deterministic Merkle root over the interval's absorbed sub-block txs ([`subblock::subblock_txs_root`]).
    /// The absorbed txs are RE-INCLUDED in `token_txs` (self-contained — the block IS the data, no DA problem;
    /// Will 2026-07-14 `[[validity-not-availability]]`); this HEADER field binds their root so the PoW commits
    /// it (Bitcoin-standard: data in body, root in header). `None` ⇒ no sub-blocks absorbed ⇒ replay-parity
    /// preserved (the `coinbase`/`pow`/`timestamp`/`bonds` additive precedent). Bound into [`header_digest`]
    /// option-tagged, so under `pow_enforced` a solved seal cannot be replayed onto a swapped soft-chain. A
    /// verifier recomputes it over the block's own re-included txs ([`subblock::verify_absorption_root`]); it
    /// also enables light-client inclusion proofs against the header.
    pub subblock_root: Option<[u8; 32]>,
    /// Parent-block commitment (inc-2a, `docs/DESIGN-multi-producer-nakamoto.md`): the predecessor
    /// block's [`header_digest`]. Under topology B (multi-producer Nakamoto), a fork TREE needs each
    /// block to name which block it extends — canonical order alone (coords) links cells WITHIN a
    /// block, never blocks across a fork. `None` ⇒ no parent claimed (pre-inc-2a blocks + the
    /// genesis-child) ⇒ replay-parity preserved (the `subblock_root`/`timestamp`/`pow` additive
    /// precedent). Bound into [`header_digest`] option-tagged, so under `pow_enforced` a solved seal
    /// cannot be re-parented onto a different predecessor (moving a block between forks changes its
    /// header ⇒ its work no longer counts on the new fork). INERT ADDITIVE for now: the field is
    /// carried + bound, but the fork-choice path that READS it (heaviest PoS+PoM finality support,
    /// topology (ii)) is inc-2b — no consensus path reads it yet, never folded into `state_digest`.
    pub parent_hash: Option<[u8; 32]>,
    /// The rules this block was made under ([`crate::fingerprint::rules_hash`]). Required when
    /// [`Constitution::fingerprints`] is on, refused when it is off, bound into [`header_digest`].
    pub rules_hash: Option<[u8; 32]>,
    /// The results of the chain BEFORE this block ([`crate::fingerprint::state_hash`]): the scores, balances
    /// and supply its maker had reached. Before, not after, because the rulebook is a pure check of a state and
    /// a block: a wrong result in block N is therefore caught at block N + 1. Each check rescores the chain
    /// once. Same rule as `rules_hash`.
    pub prev_state_hash: Option<[u8; 32]>,
}

impl Block {
    /// Leader assembly: order the proposals canonically (consensus shuffle, not producer
    /// presentation) and pair each cell with its coordinate in that order.
    pub fn assemble(height: u64, proposals: &[(Cell, Committed)]) -> Block {
        let raw: Vec<Committed> = proposals.iter().map(|(_, c)| c.clone()).collect();
        let order = canonical_order(&raw);
        let cells = order.iter().map(|&i| proposals[i].0.clone()).collect();
        let coords = order.iter().map(|&i| raw[i].clone()).collect();
        Block {
            chain_id: 0,
            height,
            cells,
            coords,
            token_txs: Vec::new(),
            coinbase: None,
            pow: None,
            timestamp: None,
            bonds: Vec::new(),
            subblock_root: None,
            parent_hash: None,
            rules_hash: None,
            prev_state_hash: None,
        }
    }

    /// Name the network this block is for (builder; `0` by default). [`Node::propose`] calls it with the
    /// node's own [`Constitution::chain_id`].
    pub fn with_chain_id(mut self, chain_id: u64) -> Block {
        self.chain_id = chain_id;
        self
    }

    /// Attach token movements to a proposed block (builder; empty by default). Each tx is
    /// gated by [`Node::validate`] — one non-conserving movement makes the whole block invalid.
    pub fn with_token_txs(mut self, txs: Vec<TokenTx>) -> Block {
        self.token_txs = txs;
        self
    }

    /// Attach a JUL coinbase recipient (increment 2; builder, `None` by default). The issuance amount
    /// is constructed at apply time, not carried here — this only names who is paid.
    pub fn with_coinbase(mut self, recipient: Script) -> Block {
        self.coinbase = Some(recipient);
        self
    }

    /// Attach a PoW seal (M2a-1 builder; `None` by default). Records the compact target `bits` +
    /// mined `nonce`; the work it represents is derived at validation/apply (M2a-2), never carried.
    pub fn with_pow(mut self, bits: u32, nonce: u64) -> Block {
        self.pow = Some(PowSeal { bits, nonce });
        self
    }

    /// Attach a committee-attested wall-clock timestamp (inc-CLK-1 builder; `None` by default). The
    /// difficulty retarget reads it via `observed_elapsed`; monotonicity is a consensus rule and the
    /// node-local tolerance band is checked at admission, never on replay.
    pub fn with_timestamp(mut self, t: u64) -> Block {
        self.timestamp = Some(t);
        self
    }

    /// Attach Bound-B commit-deposits (L5 builder; empty by default). Each bond escrows a live JUL cell
    /// against one of this block's cells; validity + refund/burn are enforced in `validate_block`/
    /// `apply_transition` when `Constitution.submission_deposit > 0`.
    pub fn with_bonds(mut self, bonds: Vec<Bond>) -> Block {
        self.bonds = bonds;
        self
    }

    /// Commit an interval's sub-block absorption root (slice-2c builder; `None` by default). The absorbed
    /// txs themselves must ALSO be re-included via [`with_token_txs`] (the block is self-contained); this
    /// only binds their [`subblock::subblock_txs_root`] into the header so the PoW seal proves the set.
    pub fn with_subblock_root(mut self, root: [u8; 32]) -> Block {
        self.subblock_root = Some(root);
        self
    }

    /// Name this block's parent by its [`header_digest`] (inc-2a builder; `None` by default). Under
    /// topology B this is what places the block on a specific fork; bound into the header so the PoW
    /// seal proves the parent (a re-parented block is a different block).
    pub fn with_parent_hash(mut self, parent: [u8; 32]) -> Block {
        self.parent_hash = Some(parent);
        self
    }

    /// Stamp the rules and the results this block is made on, if the rulebook asks for them (builder).
    /// [`Node::propose`] calls it; `ledger` is the state the block extends.
    pub fn with_fingerprints(mut self, ledger: &Ledger, c: &Constitution) -> Block {
        (self.rules_hash, self.prev_state_hash) = if c.fingerprints {
            (Some(crate::fingerprint::rules_hash(c)), Some(crate::fingerprint::state_hash(ledger, c)))
        } else {
            (None, None)
        };
        self
    }
}

// ============ Cumulative-work clock — the canonical `now` ============
//
// Every time-denominated mechanism in Noesis measures elapsed time as CUMULATIVE WORK, not
// block-height or wall-clock: franchise decay (`horizon`), and forward — vesting `W`, dispute
// windows, the interval controller. Work is MONOTONE and REPLICA-DETERMINISTIC, so two honest
// nodes finalizing the same blocks read the same clock (folded into `Ledger::state_digest`).
//
// PRE-POW, per-block work is the constant `WORK_PER_BLOCK`, so the clock degrades EXACTLY to a
// height-clock (`work == height`). But `block_work` already takes the block, so when real PoW
// lands it returns the block's mined difficulty and every call site keeps reading ONE monotone
// clock with no change — the "right interface" the height-clock degenerate case hides behind.

/// Work contributed by one finalized block. Pre-PoW: a constant ⇒ the cumulative clock == height.
pub const WORK_PER_BLOCK: u64 = 1;

/// The work a block adds to the cumulative-work clock. When `pow_enforced` and the block carries a
/// seal with a valid compact target, this is the seal's DERIVED chainwork
/// ([`noesis_core::pow::work_from_target`]) — a verified work PROOF, since [`validate_block`] has
/// already rejected any block whose header does not meet its claimed target or whose bits differ from
/// [`Constitution::pow_bits`], so by the time this runs the `bits` are proven and are the chain's own,
/// never a producer-chosen number. Otherwise (flag off / pre-M2 / no
/// seal) it returns the constant `WORK_PER_BLOCK`, so the cumulative clock degrades to a height-clock
/// and issuance + parity are byte-identical to pre-M2. Single source of per-block work; both call
/// sites (coinbase reward + work-clock advance) already hold `params`.
pub fn block_work(b: &Block, c: &Constitution) -> u64 {
    if c.pow_enforced {
        if let Some(seal) = &b.pow {
            if let Some(target) = noesis_core::pow::compact_to_target(seal.bits) {
                return noesis_core::pow::work_from_target(&target);
            }
        }
    }
    WORK_PER_BLOCK
}

/// The canonical 32-byte PoW header commitment (M2a-2). Binds the seal to THIS block's consensus
/// content so a solved hash cannot be replayed onto a different body: it commits to `chain_id`
/// (first, since 2026-11-18, domain tag `noesis-pow-hdr-v2`: a seal mined for one network does not
/// carry over to another by editing the id), `height`, the
/// canonically-ordered `cells` (full identity + data), the `coords`, the `token_txs` (their
/// consensus-consumed bytes in PRESENTED order — standard/code_hash/args/inputs/outputs/auths — NOT
/// the canonicalized auth-free `TokenTx::digest`), the `coinbase` recipient, and the seal's `bits` +
/// `nonce`.
/// It deliberately does NOT commit a prev-block-hash (Will 2026-07-13): unlike Bitcoin, PoW here is
/// finality-EXCLUDED (reorgeable, `FINALITY_MIX`), so its job is issuance of ELASTIC energy-money
/// (JUL) + liveness + per-block Sybil-cost, NOT securing chain ordering (that is PoS+PoM finality +
/// coord-sourced canonical order). A prev-hash would be vestigial to PoW's actual role here. See
/// `docs/DESIGN-pow-work-dimension.md`. Length-prefixed + domain-separated via `noesis_core::pow`
/// so the future on-VM mirror is a move, not a rewrite.
/// Commit one cell's FULL consensus identity into a PoW-header preimage: id, lock, type_script,
/// parent (0=none / 1+u64), timestamp, data — the exact fields `apply` writes. Every variable-length
/// field is length-prefixed so the framing is injective. Shared by the block's own cells AND each
/// token_tx's inputs/outputs, so the PoW binds the precise bytes consensus consumes.
pub(crate) fn commit_cell_identity(buf: &mut Vec<u8>, cell: &Cell) {
    use noesis_core::pow::put;
    buf.extend_from_slice(&cell.id.to_le_bytes());
    buf.extend_from_slice(&cell.lock.code_hash);
    put(buf, &cell.lock.args);
    buf.extend_from_slice(&cell.type_script.code_hash);
    put(buf, &cell.type_script.args);
    match cell.parent {
        None => buf.push(0),
        Some(p) => {
            buf.push(1);
            buf.extend_from_slice(&p.to_le_bytes());
        }
    }
    buf.extend_from_slice(&cell.timestamp.to_le_bytes());
    put(buf, &cell.data);
}

pub fn header_digest(b: &Block) -> [u8; 32] {
    use noesis_core::pow::put;
    let mut buf: Vec<u8> = Vec::new();
    // v2 (2026-11-18): the chain id leads the preimage. v1 had no chain id, so a block's seal was valid
    // on every network with the same rules.
    buf.extend_from_slice(b"noesis-pow-hdr-v2");
    buf.extend_from_slice(&b.chain_id.to_le_bytes());
    buf.extend_from_slice(&b.height.to_le_bytes());
    buf.extend_from_slice(&(b.cells.len() as u64).to_le_bytes());
    for cell in &b.cells {
        commit_cell_identity(&mut buf, cell);
    }
    buf.extend_from_slice(&(b.coords.len() as u64).to_le_bytes());
    for coord in &b.coords {
        buf.extend_from_slice(&coord.height.to_le_bytes());
        buf.extend_from_slice(&coord.secret);
    }
    // Token movements: commit the CONSENSUS-CONSUMED bytes in PRESENTED order — NOT `tx.digest()`,
    // which is a canonicalized (input/output-SORTED), auth-free SIGNING view. `apply_transition`
    // appends outputs in SLICE order and per-input validity depends on `auths`, so a header that
    // committed only tx.digest would let a solved PoW replay onto a block with reordered outputs
    // (state-divergent) or swapped auths (differently-authorized at deploy). Bind the real bytes.
    buf.extend_from_slice(&(b.token_txs.len() as u64).to_le_bytes());
    for tx in &b.token_txs {
        buf.push(tx.standard as u8);
        buf.extend_from_slice(&tx.code_hash);
        put(&mut buf, &tx.args);
        buf.extend_from_slice(&(tx.inputs.len() as u64).to_le_bytes());
        for inp in &tx.inputs {
            commit_cell_identity(&mut buf, inp);
        }
        buf.extend_from_slice(&(tx.outputs.len() as u64).to_le_bytes());
        for out in &tx.outputs {
            commit_cell_identity(&mut buf, out);
        }
        buf.extend_from_slice(&(tx.auths.len() as u64).to_le_bytes());
        for auth in &tx.auths {
            put(&mut buf, auth);
        }
    }
    match &b.coinbase {
        None => buf.push(0),
        Some(s) => {
            buf.push(1);
            buf.extend_from_slice(&s.code_hash);
            put(&mut buf, &s.args);
        }
    }
    let (bits, nonce) = b.pow.as_ref().map(|s| (s.bits, s.nonce)).unwrap_or((0, 0));
    buf.extend_from_slice(&bits.to_le_bytes());
    buf.extend_from_slice(&nonce.to_le_bytes());
    // inc-CLK-2: bind the committee-attested `timestamp` (option-tagged like `coinbase`/`parent`:
    // 0 = none, 1 + LE bytes = present). Under `pow_enforced` this makes the seal a PROOF over the
    // timestamp — a solved hash cannot be replayed onto a block with an altered time, so the value the
    // monotonicity rule + the retarget's observed-time term read is not producer-malleable-post-solve.
    // Bound unconditionally (like `coinbase`); inert when `pow_enforced` is off (the digest is unused).
    match b.timestamp {
        None => buf.push(0),
        Some(t) => {
            buf.push(1);
            buf.extend_from_slice(&t.to_le_bytes());
        }
    }
    // slice-2c: bind the sub-block absorption root (option-tagged like `timestamp`/`coinbase`:
    // 0 = none, 1 + 32 bytes = present). Under `pow_enforced` this makes the seal a PROOF over the
    // absorbed soft-chain — a solved hash cannot be replayed onto a block whose sub-block set was
    // swapped. Inert when `None` (every pre-sub-block block ⇒ byte-identical digest ⇒ replay-parity).
    match b.subblock_root {
        None => buf.push(0),
        Some(root) => {
            buf.push(1);
            buf.extend_from_slice(&root);
        }
    }
    // inc-2a: bind the parent-block commitment (option-tagged like `subblock_root`/`timestamp`:
    // 0 = none, 1 + 32 bytes = present). Under `pow_enforced` this makes the seal a PROOF over the
    // parent — a solved hash cannot be re-parented onto a different predecessor, so a block's work
    // counts on exactly the fork it was mined for (the topology-B fork-tree integrity property). Inert
    // when `None` (every pre-inc-2a block ⇒ byte-identical digest ⇒ replay-parity).
    match b.parent_hash {
        None => buf.push(0),
        Some(parent) => {
            buf.push(1);
            buf.extend_from_slice(&parent);
        }
    }
    // Rules and results (2026-12-30): bound, so a solved seal cannot be moved to a block that claims other
    // rules. Added only when present, so every block made before them keeps its digest. Still unambiguous:
    // everything above says its own length, so nothing after it can be read as part of it.
    if b.rules_hash.is_some() || b.prev_state_hash.is_some() {
        for h in [b.rules_hash, b.prev_state_hash] {
            match h {
                None => buf.push(0),
                Some(h) => {
                    buf.push(1);
                    buf.extend_from_slice(&h);
                }
            }
        }
    }
    noesis_core::pow::hash(&buf)
}

/// PoW seal validity under enforcement. When `Constitution.pow_enforced`, the block MUST carry a
/// seal that claims the chain's own bits ([`Constitution::pow_bits`]) and whose [`header_digest`]
/// meets that target — a verified work PROOF at the chain's difficulty. A seal is cheap to make at an
/// easy target, so checking the seal only against the bits it names (as before 2026-11-18) let the
/// producer choose the difficulty, and with it the work `block_work` pays JUL and advances the clock
/// on ([P.dont-let-attacker-choose-critical-input]). When not enforced, the seal is inert data and this
/// is a no-op (byte-identical to pre-M2).
fn pow_check(b: &Block, c: &Constitution) -> Result<(), Violation> {
    if !c.pow_enforced {
        return Ok(());
    }
    let seal = b.pow.as_ref().ok_or(Violation::PowMissing)?;
    // No retarget is wired, so every height must claim the one value the chain spec set.
    if seal.bits != c.pow_bits {
        return Err(Violation::PowBitsWrong { expected: c.pow_bits, got: seal.bits });
    }
    if seal_covers(b, seal.bits) {
        Ok(())
    } else {
        Err(Violation::PowUnmet)
    }
}

/// Does the block's own header meet the target `bits` names?
fn seal_covers(b: &Block, bits: u32) -> bool {
    noesis_core::pow::compact_to_target(bits).is_some_and(|target| header_digest(b) <= target)
}

/// Clock validity under enforcement (inc-CLK-2, `docs/DESIGN-committee-attested-clock.md`). INERT at
/// `clock_enforced == false` (the timestamp stays inert additive data ⇒ byte-identical to pre-CLK-2).
/// When enforced, every block MUST carry a `timestamp` (the seal-missing analog) that STRICTLY exceeds
/// the previous block's ([`Ledger::last_timestamp`]) — the deterministic, replay-safe PAST-direction
/// bound. The FORWARD bound ("too far in my future") is node-local ([`Node::admits`]), NEVER here: a
/// replaying joiner accepts historical timestamps far outside its live tolerance (Bitcoin's MTP /
/// future-time split). NEVER-HALT: because the rule is NON-DECREASING (`≥`, not strict), a maliciously
/// far-future timestamp (e.g. `u64::MAX`) cannot even brick production — successors may reuse it — it
/// would only FREEZE the clock's forward progress (a retarget-quality degradation, never a liveness
/// halt). The node-local admission bound rejects such a block at PRODUCTION so the freeze never lands;
/// the ordering rule and its admission guard ship as ONE unit (`[[interdependent-enforcement-ships-together]]`).
fn clock_check(ledger: &Ledger, b: &Block, c: &Constitution) -> Result<(), Violation> {
    if !c.clock_enforced {
        return Ok(());
    }
    let t = b.timestamp.ok_or(Violation::TimestampMissing)?;
    // Single-sourced from the tested wall-clock kernel — NON-DECREASING (`≥`), not strict, on purpose:
    // two honest blocks may land within one clock tick, and forbidding equality would reject fast blocks
    // (`wallclock::advances_monotonically` doc). The retarget reads elapsed time separately; ordering
    // safety only needs "never runs backward."
    if crate::wallclock::advances_monotonically(t, ledger.last_timestamp) {
        Ok(())
    } else {
        Err(Violation::TimestampNotMonotone { prev: ledger.last_timestamp, got: t })
    }
}

// ============ Node — a single replica ============

/// One node: its validator identity is implicit in `validators`; it holds a [`Ledger`]
/// replica, the agreed validator set, the [`Constitution`], and a local mempool of
/// pre-consensus proposals.
pub struct Node {
    pub id: u64,
    pub ledger: Ledger,
    pub validators: Vec<Validator>,
    pub constitution: Constitution,
    pub mempool: Vec<(Cell, Committed)>,
    /// The current finality stall and each non-voter's missed-vote score, read and written only by
    /// [`Node::checkpoint_round`] when `constitution.leak_horizon > 0`. Per-replica and fed by the
    /// caller's vote sets: votes are not yet block-embedded, so two replicas agree on it only if they
    /// see the same rounds (the `Ledger::refuted` precedent). Not in `state_digest`.
    pub vote_leak: finality::VoteLeak,
}

impl Node {
    pub fn new(id: u64, validators: Vec<Validator>, constitution: Constitution) -> Self {
        // Genesis-admission validity: a coinbase split longer than the 8-bit slice-id index field would
        // wrap and mint two coinbase cells sharing an id (see `jul::coinbase_slice_id`). Reject a
        // misconfigured genesis Constitution here — fail-loud BEFORE the chain runs, never a runtime halt.
        assert!(
            constitution.coinbase_split.len() <= crate::jul::MAX_COINBASE_SPLIT,
            "coinbase_split has {} entries, exceeds MAX_COINBASE_SPLIT ({}) — slice ids would collide",
            constitution.coinbase_split.len(),
            crate::jul::MAX_COINBASE_SPLIT,
        );
        // Work-clock ceiling precondition (inc-M3-2, DESIGN-M3 §5): an INFINITE ceiling under either
        // `pow_enforced` (real difficulty ⇒ a hard block can jump the clock arbitrarily) or `vesting_w > 0`
        // (a live vesting cliff to jump) ships the vesting-collapse attack live. A finite ceiling is
        // therefore a genesis-admission precondition of both — reject the misconfigured Constitution here
        // (fail-loud BEFORE the chain runs; never a runtime halt, per [[noesis-never-halt-chain]]).
        assert!(
            !(constitution.pow_enforced && constitution.work_clock_ceiling == u64::MAX),
            "pow_enforced requires a FINITE work_clock_ceiling (got u64::MAX) — an infinite clock \
             ceiling lets one hard block collapse the vesting window",
        );
        // Difficulty precondition (2026-11-18): under `pow_enforced` every seal must claim `pow_bits`, so a
        // chain that enforces PoW with bits no seal can meet would refuse every block. Fail loud at genesis.
        assert!(
            !constitution.pow_enforced || noesis_core::pow::compact_to_target(constitution.pow_bits).is_some(),
            "pow_enforced requires valid pow_bits (got {:#010x}, which decodes to no target)",
            constitution.pow_bits,
        );
        assert!(
            !(constitution.vesting_w > 0 && constitution.work_clock_ceiling == u64::MAX),
            "vesting_w > 0 requires a FINITE work_clock_ceiling (got u64::MAX) — an infinite clock \
             ceiling lets one hard block mature every pending cell past the vesting cliff at once",
        );
        // Bound-B / PoW interaction (L5): the block `bonds` are consensus-consumed, state-affecting bytes
        // that are NOT yet committed in `header_digest`. Under `pow_enforced` an unbound bonds field is
        // the exact PoW-replay malleability the header guards against (a solved seal relayed onto a block
        // with swapped/stripped bonds). So an active deposit under PoW is a genesis-admission error until
        // the header binds bonds (deferred with the inc-CLK-2 header rev) — fail-loud, never a live hole.
        assert!(
            !(constitution.pow_enforced && constitution.submission_deposit > 0),
            "submission_deposit > 0 under pow_enforced requires header-bound bonds (not yet shipped) — \
             gate the deposit until the header binds `bonds`",
        );
        // Bound-B forfeiture BURNS the bonded cell. Without control binding
        // (`Constitution::control_binding`), an empty auth authorizes any spend, so an active deposit
        // would let a producer bond — and burn — a VICTIM's cell. Gate activation behind control binding
        // so the destruction rule never ships ahead of the auth that proves ownership (the inc-CLK-1
        // lesson).
        assert!(
            !(constitution.submission_deposit > 0 && !constitution.control_binding),
            "submission_deposit > 0 requires control_binding (the lock-sig layer) — a bond \
             forfeiture burns a cell, so it must not activate before spends are owner-authorized",
        );
        // Clock enforcement precondition (inc-CLK-2): the monotone-timestamp rule reads a field whose
        // anti-malleability rests on the PoW committing `header_digest`. Enforcing a live ordering rule
        // on a field nothing binds is the inc-CLK-1 weaponizable shape, so `clock_enforced` requires
        // `pow_enforced` — fail-loud at genesis, never a live hole.
        assert!(
            !(constitution.clock_enforced && !constitution.pow_enforced),
            "clock_enforced requires pow_enforced — the monotone-timestamp rule needs the seal to \
             header-bind the timestamp, else it is an ordering rule on a malleable field",
        );
        // Identity keys (A1/A7): a key-change delay of 0 blocks would put a rotation or a recovery request
        // in effect in the block after it lands, with no window for the other key to cancel. Fail loud at
        // genesis.
        assert!(
            !(constitution.key_rotation && constitution.key_change_delay_blocks == 0),
            "key_rotation requires key_change_delay_blocks > 0 — the other key needs blocks in which to \
             cancel a rotation or a recovery request",
        );
        Node {
            id,
            ledger: Ledger::new(),
            validators,
            constitution,
            mempool: Vec::new(),
            vote_leak: finality::VoteLeak::default(),
        }
    }

    /// Gossip a proposal into the local mempool (pre-consensus). Returns `true` if the
    /// proposal was admitted, `false` if the mempool is at its `max_mempool` cap and the
    /// proposal was rejected. The cap is resource-DoS bound A: it bounds mempool memory
    /// and downstream per-proposal compute against a flood of cheap, well-formed-but-
    /// worthless cells, deterministically and independently of any economic assumption.
    /// Reject-when-full (not evict-by-quality) is the lean v1 rule — quality-prioritised
    /// eviction needs an at-admission quality signal, which is Bound B's commit-deposit.
    /// See `docs/RESOURCE-DOS-BOUNDING.md`.
    pub fn submit(&mut self, cell: Cell, coord: Committed) -> bool {
        if self.mempool.len() >= self.constitution.max_mempool {
            return false;
        }
        self.mempool.push((cell, coord));
        true
    }

    /// Leader move: assemble the next block from the local mempool, for this node's chain.
    pub fn propose(&self) -> Block {
        Block::assemble(self.ledger.height + 1, &self.mempool)
            .with_chain_id(self.constitution.chain_id)
            .with_fingerprints(&self.ledger, &self.constitution)
    }

    /// Honest-verifier at the block level: a node votes YES iff the block passes every
    /// check it can verify against its OWN replica. (1) it extends our chain by one,
    /// (2) cells and coords align, (3) the coords are in canonical commit order (a
    /// producer-favorable reorder is rejected before any state math — no probe signal),
    /// (4) every coordinate's height matches the block (single-block batch in v1),
    /// (5) every token movement conserves under its standard and spends only live inputs (an
    /// unauthorized mint / non-conserving transfer / phantom input makes the whole block invalid
    /// — value cannot be forged into a finalized block), AND (6) no input is spent twice within
    /// the block (within-block double-spend; the cross-block half is enforced by [`apply`] retiring
    /// consumed inputs from the live set).
    pub fn validate(&self, b: &Block) -> bool {
        // Thin caller of the rulebook's acceptance gate ([`validate_block`]). Block validity is
        // now defined in exactly ONE place, shared with [`apply_block`] and its Phase 2-4 consumers.
        validate_block(&self.ledger, b, &self.constitution).is_ok()
    }

    /// A node's vote on a proposal is its honest local validation.
    pub fn vote(&self, b: &Block) -> bool {
        self.validate(b)
    }

    /// NODE-LOCAL admission (inc-CLK-2 ingress) — the NON-DETERMINISTIC half of clock validity, kept
    /// OUT of [`Node::validate`]/[`validate_block`] (the replay path) by construction. A node accepting a
    /// freshly-produced block runs this against its OWN live clock reading `local_now`: the block must
    /// (a) pass deterministic [`Node::validate`] AND (b) carry a `timestamp` within `delta` of `local_now`
    /// ([`timestamp_admissible`]). (b) is the FORWARD-skew bound: a far-future (e.g. `u64::MAX`) timestamp
    /// is rejected here at production by every honest node, so it never enters the canonical chain where it
    /// would FREEZE the non-decreasing clock's forward progress (a retarget-quality attack). `delta`
    /// is the ⚑ Will-ratified tolerance (2026-07-14: 120 s, ≈ the ordering-block interval); it is NODE-LOCAL
    /// config, NOT a [`Constitution`] field — δ reflects a node's own clock trust, not consensus. The live
    /// accept-loop call-site (noesisd) is deploy-coupled; this exposes the ingress + its property for test.
    pub fn admits(&self, b: &Block, local_now: u64, delta: u64) -> bool {
        self.validate(b) && timestamp_admissible(b, local_now, delta)
    }

    /// Does a proposed checkpoint finalize *at the current clock*? Sources `now` from the
    /// cumulative-work clock ([`Ledger::now`]) rather than an externally-supplied counter — the
    /// wiring that makes work the canonical time base for the finality/liveness decision (and,
    /// forward, for every mechanism that reads `now`: vesting `W`, dispute windows, the interval
    /// controller). `voters_for` are the validators supporting the checkpoint; `all` is the set.
    pub fn checkpoint_finalizes(&self, voters_for: &[Validator], all: &[Validator]) -> bool {
        finalizes(&self.constitution, voters_for, all, self.ledger.now())
    }

    /// The A4-accountable [`Node::checkpoint_finalizes`] — sources `now` from the work clock exactly
    /// like [`Node::checkpoint_finalizes`], but runs the equivocation guard (slash-before-count) over
    /// the epoch `ballots` = `(validator_id, proposal_id)` pairs. Returns `(finalizes?,
    /// equivocator_ids)`: a double-signer's weight is stripped from BOTH the supporting set and the
    /// basis before any weight is summed, so a tainted vote can never contribute to finalization — the
    /// property bare [`Node::checkpoint_finalizes`] (a stateless weight predicate with no vote history)
    /// structurally cannot provide. This wires the built A4 guard onto the LIVE finality path, closing
    /// the finality-SAFETY half of the code's own `[GAP]` "Lifecycle omitted: equivocation slashing".
    ///
    /// HONEST SCOPE: the tainted vote is void on the DECISION here. Making the slash PERSIST — durably
    /// reducing a validator's stake across epochs via [`crate::consensus::slash`] — needs a persistent
    /// validator registry (the T1 network build); the single-process devnet rebuilds its set each
    /// round, so this returns the equivocator ids for a persistent caller to slash.
    pub fn checkpoint_finalizes_guarded(
        &self,
        voters_for: &[Validator],
        all: &[Validator],
        ballots: &[(u64, u64)],
    ) -> (bool, Vec<u64>) {
        finalizes_guarded(&self.constitution, voters_for, all, ballots, self.ledger.now())
    }

    /// One finality ROUND under the missed-finality-vote decay: decide this round's checkpoint with
    /// the leak as it stands, then record the outcome ([`finality::VoteLeak::record`]). The decision
    /// reads the work clock exactly like [`Node::checkpoint_finalizes`]. With
    /// `constitution.leak_horizon == 0` (the default) this IS [`Node::checkpoint_finalizes`] and
    /// leaves `vote_leak` untouched.
    ///
    /// Participation = being in `voters_for` for THIS chain's checkpoint. A vote for a competing
    /// proposal counts as a miss here, as in Ethereum's leak; otherwise a captor could hold a stall
    /// forever by voting for a decoy every round. The cost is the partition case: each side of a
    /// long split leaks the other (see `SECURITY.md` section 5; a quorum floor above 3/4 stops both sides
    /// finalizing). This path does not run the equivocation guard; compose with
    /// [`Node::checkpoint_finalizes_guarded`] upstream if both are needed.
    pub fn checkpoint_round(&mut self, voters_for: &[Validator], all: &[Validator]) -> bool {
        let c = &self.constitution;
        if c.leak_horizon == 0 {
            return self.checkpoint_finalizes(voters_for, all);
        }
        let ok = finality::finalizes_pos_pom_leaking(
            voters_for,
            all,
            &self.vote_leak,
            c.leak_horizon,
            self.ledger.now(),
            c.horizon,
            c.decay_pos,
            c.threshold_bps,
            c.quorum_floor_bps,
        );
        let (grace, leak_horizon) = (c.leak_grace, c.leak_horizon);
        self.vote_leak.record(all, voters_for, ok, grace, leak_horizon);
        ok
    }

    /// The cleared-score bridge (DESIGN-vesting-W §2.3, build-stage §3.2) — the production
    /// `Standing → Validator.pom` source on the finality path. Returns PoM finality weight per
    /// contributor (`type_script.args`) computed over ONLY the cells that have CLEARED the vesting
    /// window: `finalized_at ≤ now − W` (cliff, D2). A cell younger than `W` is *pending* — it
    /// still earns reward/influence via [`Ledger::pom`] (the full, uncleared attribution), but
    /// contributes ZERO here, so gamed value gets a full `W`-window of dispute exposure before it
    /// can vote its own finalization (§2.4). Callers assembling the validator set source each
    /// `Validator.pom` from this map (absent contributor ⇒ 0), replacing the test-constructor value.
    ///
    /// CONSENSUS-AFFECTING: unlike [`Ledger::pom`] (all finalized cells), this is what feeds the
    /// finality decision. Properties that fall out of the definition:
    ///   * **Genesis** (§2.5): nothing has aged ⇒ the map is empty ⇒ every sourced `Validator.pom`
    ///     is 0 ⇒ bonded PoS carries finality from block zero. No special-case code.
    ///   * **`W == 0`** (the inert default): `now − 0 = now`, and every finalized cell has
    ///     `finalized_at ≤ now`, so ALL clear ⇒ this equals the full attribution map exactly.
    ///
    /// Sources `W` and the similarity floor from the [`Constitution`]. `now` is the cumulative-work
    /// clock ([`Ledger::now`]). Filtering preserves canonical commit order, so the similarity floor
    /// evaluates the cleared cells among themselves deterministically ⇒ replica-identical.
    ///
    /// Phase 3 (dispute-during-`W`, BUILT): a refutation that LANDS on a still-pending cell records
    /// it in [`Ledger::refuted`] (via [`Node::record_refutation`]); this map filters those cells out
    /// as a SECOND gate beside the cliff, so a gamed cell refuted before it ages past `W` never
    /// contributes finality weight (forward-only — past checkpoints untouched).
    pub fn finality_pom_weight(&self) -> HashMap<Vec<u8>, u64> {
        finality_weight(&self.ledger, &self.constitution, &self.ledger.refuted)
    }

    /// Phase 3 (dispute-during-`W`): record a LANDED refutation so its target cell is excluded from
    /// all FUTURE [`Node::finality_pom_weight`] (forward-only). A refutation "lands" iff the dispute
    /// [`crate::dispute::Settlement`] actually CANCELED unvested value (`canceled > 0.0`) — an UPHELD
    /// challenge or a guarded acquittal returns a zero/empty settlement and records NOTHING, so an
    /// unrefuted cell is never excluded. Idempotent (a `HashSet`). Touches no finalized state
    /// (`cells` / `finalized_at` / the digest) ⇒ no block un-finalizes; only future finality weight
    /// loses the bad cell. `target` is the challenged cell id (the dispute layer's `Challenge.target`,
    /// the same id space `finalized_at` / `finality_pom_weight` key on).
    pub fn record_refutation(&mut self, target: u64, settlement: &crate::dispute::Settlement) {
        if settlement.canceled > 0.0 {
            self.ledger.refuted.insert(target);
        }
    }

    /// Apply a finalized block: the in-place state transition. Delegates to the pure rulebook
    /// [`apply_transition`] (the extracted body) so `Node::apply` and the value-returning
    /// [`apply_block`] share ONE definition of the transition. Precondition (unchanged): `b` has
    /// already passed [`Node::validate`] in the consensus flow — [`apply_transition`] performs no
    /// validation, exactly as this method did before the extraction (byte-identical behaviour).
    pub fn apply(&mut self, b: &Block) {
        apply_transition(&mut self.ledger, b, &self.constitution);
    }

    /// Drop mempool entries (called after a block finalizes; v1 clears the whole pool since
    /// the round's proposals are all included).
    pub fn clear_mempool(&mut self) {
        self.mempool.clear();
    }
}

/// The body of [`Node::finality_pom_weight`], over a ledger and a rulebook. `refuted` is a parameter
/// because the results fingerprint ([`crate::fingerprint::state_hash`]) needs the weight before disputes,
/// which are not in blocks yet.
pub(crate) fn finality_weight(ledger: &Ledger, c: &Constitution, refuted: &HashSet<u64>) -> HashMap<Vec<u8>, u64> {
    // clearing frontier: a cell clears iff its finalization work-time is at least `W` old.
    // `saturating_sub` floors at 0 (pre-genesis / W > now ⇒ frontier 0 ⇒ nothing clears, since
    // every stamp is ≥ 1: `block_work ≥ 1` so the first block advances the clock past 0).
    let frontier = ledger.now().saturating_sub(c.vesting_w);
    let cleared: Vec<Cell> = ledger
        .cells
        .iter()
        .filter(|cell| {
            // (1) vesting cliff — fail closed on the safety input: a cell with no stamp (cannot
            // occur — `cells` and `finalized_at` are written in the same `apply` pass — but do not
            // assume) is treated as pending, never cleared.
            let past_cliff = ledger.finalized_at.get(&cell.id).is_some_and(|&f| f <= frontier);
            // (2) Phase-3 dispute gate — a cell refuted while pending is stripped from finality
            // weight forever (forward-only). AND-ed with the cliff so a refuted cell never clears
            // here even once it ages past `W`.
            past_cliff && !refuted.contains(&cell.id)
        })
        .cloned()
        .collect();
    // the genesis rule keys on the CHAIN's first cell, not the first cleared one
    let genesis = if c.genesis_unscored { ledger.cells.first().map(|cell| cell.id) } else { None };
    crate::pom_scores_with_oracle_unscoring(&crate::NoveltyOracleV0, &cleared, c.theta_sim_q16, genesis)
}

// ============ apply_block — the single rulebook (pure, deterministic) ============
//
// The complete state transition, extracted as a pure function of (previous state, block):
// same inputs ⇒ same output, byte-for-byte, forever. No I/O, no clock (only the derived
// cumulative-work counter, which is itself part of the state), no randomness, no floats — the
// purity verdict in `docs/rulebook-map.md` §4, verified at source. `Node::validate` and
// `Node::apply` are now thin callers, so consensus behaviour is defined in exactly ONE place:
// the function the commitment layer (Phase 2), the zkVM guest (Phase 3), and the formal spec
// (Phase 4) all consume. Extraction preserves behaviour bit-identically — see the replay-parity
// test `node/tests/apply_block_parity.rs`.

/// Why a block was rejected by the rulebook — one variant per acceptance check in
/// [`validate_block`]. Carrying the reason (vs a bare `bool`) is what the `Result` shape of
/// [`apply_block`] gives the zkVM guest and the Phase-4 invariant proofs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Violation {
    /// (1) block does not extend the chain by exactly one.
    HeightMismatch { expected: u64, got: u64 },
    /// (2) cells and coords are not 1:1.
    CellCoordCountMismatch { cells: usize, coords: usize },
    /// (3) empty block.
    EmptyBlock,
    /// (4) coords are not in canonical commit order (a producer reorder).
    NonCanonicalOrder,
    /// (5) a coordinate's height does not equal the block height.
    CoordHeightMismatch,
    /// (6) a token movement is not ledger-valid, an input identity is spent twice in-block, or an output
    /// recreates a token cell that is live, already spent, or also produced in this block.
    TokenTxInvalidOrDoubleSpend,
    /// (7) PoW is enforced (`Constitution.pow_enforced`) but the block carries no seal.
    PowMissing,
    /// (8) PoW is enforced but the seal's header hash does not meet its claimed compact target (or
    /// the target is malformed) — the claimed work is not backed by a valid proof.
    PowUnmet,
    /// (9) Bound-B is active (`submission_deposit > 0`) but the block's bond set does not cover its
    /// cells 1:1 (a missing bond, a duplicate, or a bond for an absent cell), OR bonds are present while
    /// the deposit is inert (`== 0`, fail-closed — no ambiguous voluntary-bond half-config).
    BondCoverage,
    /// (10) a bond's escrowed deposit is not a live JUL cell of the required denomination/amount, is not
    /// authorized, or collides (bond-vs-bond, or bond-vs-token-input) within the block — the
    /// fake/underfunded/stolen/double-spent-bond class.
    BondInvalid,
    /// (11) Clock is enforced (`Constitution.clock_enforced`) but the block carries no `timestamp`
    /// (the seal-missing analog: an enforced clock requires the field the rule reads).
    TimestampMissing,
    /// (12) Clock is enforced and the block's `timestamp` runs BACKWARD — less than the previous
    /// block's ([`Ledger::last_timestamp`]). Equality is allowed (same-tick blocks, per the kernel).
    /// The forward bound ("too far ahead") is node-local ([`Node::admits`]), never this replay path.
    TimestampNotMonotone { prev: u64, got: u64 },
    /// (0) the block names another network: its `chain_id` is not [`Constitution::chain_id`]
    /// (2026-11-18). Checked first, so a foreign block is refused for being foreign.
    WrongChain { expected: u64, got: u64 },
    /// (7b) PoW is enforced and the seal claims bits other than the chain's
    /// ([`Constitution::pow_bits`]), whether or not its hash meets them (2026-11-18).
    PowBitsWrong { expected: u32, got: u32 },
    /// (13) an identity-key tx breaks its rule (a wrong or retired signer, a cold key that does not match
    /// the identity's commitment, a hot key acting on a frozen identity, a second pending key change, a
    /// spent one-time index, a forged output, two operations for one identity, the lane off), or a
    /// contribution by an identity with a key record carries a retired key's label, uses the leaf kept
    /// for a rotation, or is credited to a frozen identity ([`crate::identity_key::check_block`],
    /// 2026-11-18).
    IdentityKey { reason: &'static str },
    /// (14) a contribution's id is already taken: by a committed cell, or by another cell in the same
    /// block. One id names one cell, so a parent link cannot be re-pointed by reusing an id (2026-12-20).
    DuplicateCellId { cell: u64 },
    /// (15) a contribution's `parent` names no cell committed in an EARLIER block: dangling, itself, a
    /// cell in the same block, or one not yet made. The rulebook form of the RPC door's dangling-parent
    /// refusal, so the provenance graph is acyclic on every path (2026-12-20).
    ParentNotCommitted { cell: u64, parent: u64 },
    /// (16) the block was made under other rules: its [`Block::rules_hash`] is not this rulebook's
    /// ([`crate::fingerprint::rules_hash`]), or it carries none on a chain that requires one, or one on a
    /// chain that does not use them. Checked right after the chain id (2026-12-30).
    RulesDiffer { expected: Option<[u8; 32]>, got: Option<[u8; 32]> },
    /// (17) same rules, different answer: the results the block builds on ([`Block::prev_state_hash`]) are
    /// not the ones this node computed from the blocks before it (2026-12-30).
    ResultsDiffer { expected: Option<[u8; 32]>, got: Option<[u8; 32]> },
}

impl Violation {
    /// What a person needs to hear when two nodes disagree about the rules or the results; `None` for every
    /// other violation. One wording for the producer, a follower, a joiner and a replay.
    pub fn disagreement(&self) -> Option<String> {
        let short = |h: &Option<[u8; 32]>| match h {
            None => "none".to_string(),
            Some(h) => h[..8].iter().map(|b| format!("{b:02x}")).collect(),
        };
        match self {
            Violation::RulesDiffer { expected, got } => Some(format!(
                "it was made under other rules (its rules fingerprint is {}, this node's is {}): one side changed a \
                 setting or runs another version",
                short(got),
                short(expected)
            )),
            Violation::ResultsDiffer { expected, got } => Some(format!(
                "it builds on other results (its fingerprint of the scores and balances before it is {}, this node \
                 computed {}): either the blocks before it are not the ones this node holds, or the two programs \
                 score or count them differently",
                short(got),
                short(expected)
            )),
            _ => None,
        }
    }
}

/// The acceptance gate: the six conjoined checks of the old `Node::validate`, returning the typed
/// [`Violation`] instead of a `bool`. Pure over `(&state, &block)` — no `Node`, no I/O, no clock.
pub fn validate_block(ledger: &Ledger, b: &Block, c: &Constitution) -> Result<(), Violation> {
    if b.chain_id != c.chain_id {
        return Err(Violation::WrongChain { expected: c.chain_id, got: b.chain_id });
    }
    // (16)+(17) First, because every later check reads the rules and the results: a node that differs on
    // either should hear that, not the bad signature or missing cell it leads to.
    let expected = c.fingerprints.then(|| crate::fingerprint::rules_hash(c));
    if b.rules_hash != expected {
        // A seal that does not meet the target it names was not mined over these bytes: a damaged or forged
        // block, not somebody on other rules. Saying "other rules" would send the operator the wrong way.
        if c.pow_enforced && b.pow.as_ref().is_some_and(|seal| !seal_covers(b, seal.bits)) {
            return Err(Violation::PowUnmet);
        }
        return Err(Violation::RulesDiffer { expected, got: b.rules_hash });
    }
    if b.height != ledger.height + 1 {
        return Err(Violation::HeightMismatch { expected: ledger.height + 1, got: b.height });
    }
    // Before the results, which cost a rescoring of the chain: a block with no work must not buy one.
    pow_check(b, c)?;
    let expected = c.fingerprints.then(|| crate::fingerprint::state_hash(ledger, c));
    if b.prev_state_hash != expected {
        return Err(Violation::ResultsDiffer { expected, got: b.prev_state_hash });
    }
    if b.cells.len() != b.coords.len() {
        return Err(Violation::CellCoordCountMismatch { cells: b.cells.len(), coords: b.coords.len() });
    }
    if b.cells.is_empty() {
        return Err(Violation::EmptyBlock);
    }
    if !is_canonical_order(&b.coords) {
        return Err(Violation::NonCanonicalOrder);
    }
    if !b.coords.iter().all(|c| c.height == b.height) {
        return Err(Violation::CoordHeightMismatch);
    }
    // (14)+(15) provenance integrity (2026-12-20). The RPC door hands out fresh ids and refuses a parent
    // that names no finalized contribution, but the rulebook checked neither, so a producer could commit
    // a dangling, self, same-block or forward parent, or reuse an id to re-point one. A two-cell parent
    // cycle then earned `value_v5` downstream flow with no outside use. With both checks here, every
    // parent was committed in an EARLIER block and an id names exactly one cell, so the provenance graph
    // is acyclic by construction on every path (producer, follower, replay, sync, reorg), not only RPC.
    let committed: HashSet<u64> = ledger.cells.iter().map(|c| c.id).collect();
    let mut in_block: HashSet<u64> = HashSet::new();
    for cell in &b.cells {
        if committed.contains(&cell.id) || !in_block.insert(cell.id) {
            return Err(Violation::DuplicateCellId { cell: cell.id });
        }
        if let Some(parent) = cell.parent {
            if !committed.contains(&parent) {
                return Err(Violation::ParentNotCommitted { cell: cell.id, parent });
            }
        }
    }
    if !token_txs_conserve_and_single_use(ledger, b, c) {
        return Err(Violation::TokenTxInvalidOrDoubleSpend);
    }
    // (13) identity keys (A1/A7): every key operation, and the key label of each contribution by an
    // identity with a key record. In the rulebook, so producer, follower, store replay, sync and reorg agree.
    crate::identity_key::check_block(ledger, b, c).map_err(|reason| Violation::IdentityKey { reason })?;
    clock_check(ledger, b, c)?; // (11)+(12) inc-CLK-2 monotone timestamp; inert when clock_enforced == false
    check_bonds(ledger, b, c)?; // (9)+(10) Bound-B commit-deposits (L5); inert when submission_deposit == 0
    Ok(())
}

/// Canonical message a bond's `auth` signs (L5) — binds the authorization to THIS (for_cell, deposit)
/// so a signature cannot be replayed onto a different bond. Domain-separated; length-prefixed for
/// injectivity. Matters only on a chain with `control_binding` on (an empty auth authorizes otherwise).
fn bond_message(for_cell: u64, deposit: &Cell) -> [u8; 32] {
    use noesis_core::pow::{hash, put};
    let mut buf: Vec<u8> = Vec::new();
    buf.extend_from_slice(b"noesis-bond-v1");
    buf.extend_from_slice(&for_cell.to_le_bytes());
    buf.extend_from_slice(&deposit.id.to_le_bytes());
    buf.extend_from_slice(&deposit.lock.code_hash);
    put(&mut buf, &deposit.lock.args);
    buf.extend_from_slice(&deposit.type_script.code_hash);
    put(&mut buf, &deposit.type_script.args);
    put(&mut buf, &deposit.data);
    hash(&buf)
}

/// Bound-B validity (L5, `docs/RESOURCE-DOS-BOUNDING.md` §Bound B). INERT at `submission_deposit == 0`
/// (bonds must be absent ⇒ byte-identical to pre-L5). When active, every cell is bonded 1:1 and each
/// bond escrows a REAL live JUL cell (never a producer-asserted number — [P·dont-let-attacker-choose-
/// critical-input]): full-identity match in `token_cells`, `is_jul`, `amount ≥ submission_deposit`,
/// owner-authorized, and single-use (unique among bonds AND disjoint from every token-tx input in the
/// block — closing the bond-a-cell-and-also-spend-it escape where the burn's `retain` would no-op).
fn check_bonds(ledger: &Ledger, b: &Block, c: &Constitution) -> Result<(), Violation> {
    if c.submission_deposit == 0 {
        // fail-closed: no ambiguous "voluntary bond under an inert deposit" half-config.
        return if b.bonds.is_empty() { Ok(()) } else { Err(Violation::BondCoverage) };
    }
    // Coverage: exactly one bond per cell, keyed by `for_cell`.
    if b.bonds.len() != b.cells.len() {
        return Err(Violation::BondCoverage);
    }
    let cell_ids: HashSet<u64> = b.cells.iter().map(|cl| cl.id).collect();
    let mut covered: HashSet<u64> = HashSet::new();
    // Seed the single-use set with every token-tx input identity so a bond cannot double-use a cell a
    // token movement already spends in the same block.
    let mut consumed: HashSet<(u64, Script, Script, Vec<u8>)> = HashSet::new();
    for tx in &b.token_txs {
        for inp in &tx.inputs {
            consumed.insert((inp.id, inp.lock.clone(), inp.type_script.clone(), inp.data.clone()));
        }
    }
    for bond in &b.bonds {
        if !cell_ids.contains(&bond.for_cell) || !covered.insert(bond.for_cell) {
            return Err(Violation::BondCoverage); // bond for an absent cell, or a duplicate bond
        }
        let d = &bond.deposit;
        // real JUL, full-identity live, funded — the amount is READ from the finalized cell, not declared.
        if !crate::jul::is_jul(d) {
            return Err(Violation::BondInvalid);
        }
        let live = ledger.token_cells.iter().any(|cl| {
            cl.id == d.id && cl.lock == d.lock && cl.type_script == d.type_script && cl.data == d.data
        });
        if !live || crate::tokens::fungible::amount(d) < c.submission_deposit {
            return Err(Violation::BondInvalid);
        }
        // control: a bond is a spend ⇒ owner-authorized (empty auth authorizes only with binding off).
        if !TokenTx::spend_is_authorized(d, &bond.auth, &bond_message(bond.for_cell, d), c.control_binding) {
            return Err(Violation::BondInvalid);
        }
        // single-use: unique among bonds AND disjoint from token-tx inputs.
        if !consumed.insert((d.id, d.lock.clone(), d.type_script.clone(), d.data.clone())) {
            return Err(Violation::BondInvalid);
        }
    }
    Ok(())
}

/// NODE-LOCAL admission SEMANTICS (inc-CLK-1) — is a block's committee-attested `timestamp` acceptable
/// to a validating node RIGHT NOW, given that node's own live clock reading `local_now` and the
/// tolerance band `delta`? This is the NON-DETERMINISTIC half of timestamp validity: it MUST NEVER
/// enter `validate_block`/`Node::validate`/`apply_block` or `state_digest`, because `sync.rs`
/// re-validates HISTORICAL blocks through `Node::validate` and a clock check there would make a joiner
/// reject the entire canonical chain (every old timestamp is far outside `delta` of the joiner's
/// present clock). Shipped as a pure, tested helper (the pow-arithmetic precedent) — inc-CLK-2 wires it
/// at the live-proposal INGRESS (the daemon/vote path), where it bounds the magnitude the monotonicity
/// rule then orders. A `None` timestamp is admissible (inert). `delta` is a ⚑ Will-ratified number
/// (design §5): no default is provided on purpose — too tight ⇒ honest clock-skew false-alarms, too
/// loose ⇒ a bounded ±delta grind margin. Symmetric (bounds a future- and a past-dated value alike).
pub fn timestamp_admissible(b: &Block, local_now: u64, delta: u64) -> bool {
    b.timestamp
        .map_or(true, |t| crate::wallclock::within_tolerance(t, local_now, delta))
}

/// Checks (5)+(6) over the ledger's token-cell set: each tx is ledger-valid (conserves AND spends
/// only live inputs — [`TokenTx::is_valid_in_ledger`]), AND no input identity is consumed more than
/// once across the whole block. Extracted from the old `Node` method so it is callable without a
/// `Node`. Identity is the consensus-derived tuple `(id, lock, type_script)`, not a producer-asserted
/// nullifier — the crypto nullifier / on-VM UTXO-set retirement is the deploy-coupled layer; this
/// reference set models both block scopes.
fn token_txs_conserve_and_single_use(ledger: &Ledger, b: &Block, c: &Constitution) -> bool {
    // Identity-key txs are not value movements: `identity_key::check_block` checks them, and their
    // cells are confined to them (`TokenTx::is_valid`), so they can share no input with a value tx.
    let value = b.token_txs.iter().filter(|t| t.standard != TokenStandard::IdentityKey);
    conserve_and_single_use(&ledger.token_cells, &ledger.spent_token_cells, value, c.control_binding)
}

/// Conserve + single-use for a batch of value txs against a live cell set — the SINGLE consensus rule
/// for value movement, shared by the SETTLEMENT tier ([`token_txs_conserve_and_single_use`], over the
/// block's `token_txs` vs the finalized set) and the SUB-BLOCK fast tier
/// ([`crate::subblock::validate_sub_block`], over the provisional soft-chain overlay). Single-sourcing
/// the two is load-bearing: a soft-confirm must never accept a tx settlement will reject, or the fast
/// tier would soft-confirm a guaranteed revert. Each tx must: conserve its DECLARED token + spend only
/// live inputs (`is_valid_in_ledger`); not inflate JUL (`jul_out ≤ jul_in`, measured by the cells' real
/// `is_jul` identity, since the coinbase is the money layer's sole inflation channel); not squat a
/// reserved coinbase id; consume each input at most once; and produce only cells that never existed
/// before (not live, not in `spent`, not twice in the batch). `control_binding` is the chain's
/// [`Constitution::control_binding`] (whether an unsigned input still authorizes).
pub(crate) fn txs_conserve_and_single_use(
    live: &[Cell],
    spent: &SpentCells,
    txs: &[TokenTx],
    control_binding: bool,
) -> bool {
    conserve_and_single_use(live, spent, txs.iter(), control_binding)
}

fn conserve_and_single_use<'a>(
    live: &[Cell],
    spent: &SpentCells,
    txs: impl Iterator<Item = &'a TokenTx>,
    control_binding: bool,
) -> bool {
    let mut produced = SpentCells::new();
    let mut consumed: HashSet<(u64, Script, Script)> = HashSet::new();
    for tx in txs {
        if !tx.is_valid_in_ledger(live, control_binding) {
            return false;
        }
        // JUL SECURITY (increment 2): JUL is conserve-or-burn-ONLY through the token path ⇒ the block
        // coinbase is the structurally unique JUL inflation channel. Measured by the CELLS' ACTUAL JUL
        // identity (`is_jul`), NEVER the tx's DECLARED `(code_hash, args)`: `is_valid_in_ledger` only
        // conserves the declared token and `apply_transition` pushes ALL outputs regardless of type, so
        // keying on the declaration would let an attacker declare a benign token and SMUGGLE JUL output
        // cells past this check (mint JUL from nothing). Keying on the real cells closes that bypass.
        // (The pay-to-issuer-lock → consume-as-authority vector both planners found is subsumed: that
        // path is also just `jul_out > jul_in`.) Coinbase mints are NOT token_txs, so they are unaffected.
        let mut jul_out: u128 = 0;
        for c in &tx.outputs {
            if crate::jul::is_jul(c) {
                jul_out = jul_out.saturating_add(crate::tokens::fungible::amount(c));
            }
        }
        let mut jul_in: u128 = 0;
        for c in &tx.inputs {
            if crate::jul::is_jul(c) {
                jul_in = jul_in.saturating_add(crate::tokens::fungible::amount(c));
            }
        }
        if jul_out > jul_in {
            return false;
        }
        // The reserved coinbase id space is protocol-only: a token-tx output may not squat a coinbase
        // id (retirement matches `(id, lock, type_script)`, so a collision could grief a real reward).
        for out in &tx.outputs {
            if out.id & crate::jul::COINBASE_ID_BIT != 0 {
                return false;
            }
            // FRESH OUTPUTS (2026-12-21): a token cell exists at most once in the chain's history. A
            // recreated SPENT cell would accept its old signature again (replay: whoever was paid from it
            // pays it back in the same shape, then re-sends the old tx). Two identical LIVE cells would
            // both retire on one spend and destroy value.
            let identity = token_cell_identity(out);
            let is_live = live
                .iter()
                .any(|c| c.id == out.id && c.lock == out.lock && c.type_script == out.type_script && c.data == out.data);
            if is_live || spent.contains(&identity) || !produced.insert(identity) {
                return false;
            }
        }
        for inp in &tx.inputs {
            let identity = (inp.id, inp.lock.clone(), inp.type_script.clone());
            // insert returns false iff this identity was already consumed in this block.
            if !consumed.insert(identity) {
                return false;
            }
        }
    }
    true
}

/// The pure state transition (no validation) — the exact body of the old `Node::apply`, reshaped to
/// thread the `Ledger` + measurement params explicitly instead of `&mut self`. DETERMINISTIC:
/// identical `(state, block, params)` ⇒ identical next state. Uses `&mut` purely as a zero-copy impl
/// detail of the owned-in/owned-out [`apply_block`]; it performs no I/O, reads no clock/rand/float.
pub(crate) fn apply_transition(state: &mut Ledger, b: &Block, params: &Constitution) {
    // TOKEN STATE TRANSITION (over the SEPARATE `token_cells` set, never `cells`):
    //   (a) CROSS-BLOCK single-use — retire each consumed token input (UTXO retirement), so a later
    //       block's existence check fails for an already-spent cell; then
    //   (b) PERSIST OUTPUTS — append each tx's produced outputs (multi-hop A→B→C flow).
    // Retire BEFORE appending; `cells`/index/`pom` are untouched here ⇒ value movement does not
    // perturb attribution. (Crypto nullifier + on-VM UTXO-set retirement are the deploy-coupled layer.)
    for tx in &b.token_txs {
        for inp in &tx.inputs {
            state.spent_token_cells.insert(token_cell_identity(inp));
            // Retire the EXACT validated cell — match the full identity INCLUDING `data`. `is_valid_in_ledger`
            // binds the input to a live cell on `(id, lock, type_script, data)`, so retirement must remove
            // precisely that cell; without the `data` clause, two cells sharing `(id, lock, type_script)` but
            // differing in `data` would BOTH retire on a single spend (Council red-team + rust-safety, high:
            // a single-use / value-loss vector). Retire == validate.
            state.token_cells.retain(|c| {
                !(c.id == inp.id
                    && c.lock == inp.lock
                    && c.type_script == inp.type_script
                    && c.data == inp.data)
            });
        }
    }
    for tx in &b.token_txs {
        for out in &tx.outputs {
            state.token_cells.push(out.clone());
        }
    }
    // JUL COINBASE (increment 2): settle this block's issuance as a Fungible cell to the producer-named
    // recipient. The amount is CONSTRUCTED here (never carried on the block), so a forged amount is
    // unrepresentable, and it is the ONLY authorized JUL inflation (token_txs are JUL-conserve-only).
    // Touches `token_cells` only — never `cells`/index/pom — so PoW/JUL stays finality-excluded by construction.
    if let Some(recipient) = &b.coinbase {
        let reward = crate::jul::reward_for_work(block_work(b, params), params.jul);
        if reward > 0 {
            let jul_type = Script {
                code_hash: crate::jul::JUL_CODE_HASH,
                args: crate::jul::JUL_ISSUER.to_vec(),
            };
            // Route the ONE constructed reward as N slices (each capped at the remaining balance, so a
            // misconfigured Σ bps > 10_000 can NEVER over-mint — it only starves the producer) + the
            // producer REMAINDER. An EMPTY split skips the loop ⇒ a single producer cell at `coinbase_id`
            // ⇒ byte-identical to pre-M3. Σ slices + producer == reward ⇒ conservation by construction.
            let mut remaining = reward;
            // Defense-in-depth for the pure path (which does not pass through `Node::new`'s admission
            // check): the index MUST stay under the 8-bit slice-id field or the id would wrap/collide.
            debug_assert!(params.coinbase_split.len() <= crate::jul::MAX_COINBASE_SPLIT);
            for (index, (lock, bps)) in params.coinbase_split.iter().enumerate() {
                let slice = (reward.saturating_mul(*bps as u128) / 10_000).min(remaining);
                if slice > 0 {
                    state.token_cells.push(Cell {
                        id: crate::jul::coinbase_slice_id(b.height, index as u64),
                        lock: lock.clone(),
                        type_script: jul_type.clone(),
                        parent: None,
                        timestamp: 0,
                        data: crate::tokens::fungible::encode(slice),
                    });
                    remaining -= slice;
                }
            }
            if remaining > 0 {
                state.token_cells.push(Cell {
                    id: crate::jul::coinbase_id(b.height),
                    lock: recipient.clone(),
                    type_script: jul_type,
                    parent: None,
                    timestamp: 0,
                    data: crate::tokens::fungible::encode(remaining),
                });
            }
            state.jul_supply.credit(reward);
        }
    }
    for cell in &b.cells {
        for key in coverage(&cell.data) {
            state.index.insert(key);
        }
        state.cells.push(cell.clone());
    }
    state.height = b.height;
    // advance the cumulative-work clock (the canonical `now`). Monotone by construction
    // (block_work ≥ 1 and saturating_add never wraps); pre-PoW this tracks height exactly.
    // inc-M3-2 (DESIGN-M3 §5): clamp the CLOCK contribution to `work_clock_ceiling` so one
    // enormous-difficulty block cannot fast-forward `now()` past every pending PoM cell's vesting
    // cliff at once. The coinbase REWARD above (line ~1016) reads UNCLAMPED `block_work` ⇒ a hard
    // block still earns full JUL; only the clock is bounded. Default `u64::MAX` ⇒ this is a no-op.
    state.work = state
        .work
        .saturating_add(block_work(b, params).min(params.work_clock_ceiling));
    // vesting stamp: `or_insert` ⇒ a cell's FIRST finalization wins (idempotent under re-apply).
    // Not folded into `state_digest` ⇒ additive; same blocks + order ⇒ same map (replica-deterministic).
    let finalized_now = state.work;
    for cell in &b.cells {
        state.finalized_at.entry(cell.id).or_insert(finalized_now);
    }
    // (inc-CLK-2): advance the monotonicity baseline. A timestamped block sets `last_timestamp` to its
    // own (validated strictly-increasing under `clock_enforced`); a `None` timestamp leaves it unchanged
    // ⇒ inert when the clock is off. Pure fold over history (excluded from `state_digest`, see the field).
    if let Some(t) = b.timestamp {
        state.last_timestamp = t;
    }
    // recompute PoM attribution over the full chain (integer Q16.16 similarity floor).
    let genesis = if params.genesis_unscored { state.cells.first().map(|c| c.id) } else { None };
    state.pom = crate::pom_scores_with_oracle_unscoring(&crate::NoveltyOracleV0, &state.cells, params.theta_sim_q16, genesis);
    // Bound-B (L5): resolve commit-deposits by the SAME per-cell novelty the attribution just used. A
    // cell that banked ZERO novelty FORFEITS its bond — retire the escrowed JUL cell with no re-output
    // (burn = retirement, the existing JUL-burn shape); a cell that banked novelty is REFUNDED by
    // leaving its bond cell live and untouched. Conservation BY CONSTRUCTION: every bond is either left
    // live or removed, so Σ posted == Σ refunded + Σ burned, and `jul_supply.issued` is never touched.
    // Gated on the active deposit ⇒ inert (byte-identical `token_cells`/digest) at `submission_deposit == 0`.
    if params.submission_deposit > 0 && !b.bonds.is_empty() {
        use crate::ValueOracle;
        let vals = crate::NoveltyOracleV0.cell_values(&state.cells, params.theta_sim_q16);
        let start = state.cells.len() - b.cells.len(); // this block's cells are the tail of state.cells
        for (i, cell) in b.cells.iter().enumerate() {
            if vals[start + i] == 0 {
                if let Some(bond) = b.bonds.iter().find(|bd| bd.for_cell == cell.id) {
                    let d = &bond.deposit;
                    // Burn EXACTLY ONE instance of the bonded cell (position + remove), never `retain`
                    // (remove-all): absent a unique nullifier, two byte-identical cells can coexist, and
                    // a remove-all would over-burn N·d for a 1·d forfeit (Council MAJOR, 2026-07-14).
                    // Deterministic: `position` finds the first match in canonical `token_cells` order.
                    if let Some(pos) = state.token_cells.iter().position(|c| {
                        c.id == d.id && c.lock == d.lock && c.type_script == d.type_script && c.data == d.data
                    }) {
                        state.token_cells.remove(pos);
                        state.spent_token_cells.insert(token_cell_identity(d));
                    }
                }
            }
        }
    }
}

/// THE RULEBOOK. Pure, deterministic `(prev_state, block) -> Result<next_state, violation>`:
/// validate the block, then apply the transition. No I/O, clock, randomness, or floats — the single
/// definition of Noesis's state transition that the commitment layer, the zkVM guest, and the formal
/// spec all consume. `params` are genesis-fixed consensus constants (the measurement frame): a
/// deterministic input, not mutable state. On rejection the (moved-in) state is dropped and the
/// typed [`Violation`] returned — an invalid block produces no next state.
pub fn apply_block(state: Ledger, b: &Block, params: &Constitution) -> Result<Ledger, Violation> {
    validate_block(&state, b, params)?;
    let mut next = state;
    apply_transition(&mut next, b, params);
    Ok(next)
}

// ============ Lock-sig verifier — post-quantum (hash-based Lamport) ============
//
// ROADMAP lock-sig DEPLOY half (verifier, (nn)) → on-VM port ((pp)). Will 2026-06-22 chose PQ. Lamport
// one-time signatures are the structurally-correct PQ choice: HASH-BASED (no lattice, no external
// crate beyond the in-tree blake2b; post-quantum hash-rooted), ONE-TIME-safe for FREE (a cell is
// consumed exactly once ⇒ its lock key signs exactly once; the UTXO/cell model IS Lamport's safety
// precondition, a SubstrateGeometryMatch), HASH-ROOTED key (a 32-byte blake2b root fits `lock.args`).
//
// SINGLE SOURCE (lean, same pattern as `finalization_fixed`): the verify arithmetic + keygen/sign live
// in `noesis-core::lamport` so the on-VM lock-script type-script and the node validate with ONE
// implementation. The node only ever VERIFIES; keygen/sign are key-holder (wallet) tooling exposed for
// tests. 🔬 the 16 KiB one-time signature is Lamport's known size tradeoff (Winternitz/SPHINCS+
// compression is the deferred optimization).
pub(crate) use noesis_core::lamport;

// ============ Finalization decision ============

/// Does a block finalize under the constitution, given the validators that voted for it?
///
/// T3 WIRING (ROADMAP decision #3, LOCKED 2026-06-20): the live finalization decision routes
/// through [`finality::finalizes_pos_pom`] — PoS+PoM only, PoW EXCLUDED from finality — not the
/// PoW-inclusive `c.mix`. PoW's finality is probabilistic/reorgeable, so counting freshly-mined
/// PoW weight as final is a safety vector (RESEARCH-NETWORK-CONSENSUS.md / Casper-FFG-class
/// pattern); PoW still secures production/ordering/sybil-cost via the constitution mix elsewhere.
/// The anti-concentration floor additionally forces BOTH the capital (PoS) and value (PoM) axes to
/// participate, so PoM's 60% cannot unilaterally finalize (T11 capital-orthogonality, in code).
///
/// `finalizes_pos_pom` REUSES `consensus::finalizes_hybrid` internally (with the PoW-free
/// `FINALITY_MIX`), so the 235-test core rule is intact; the `c.mix` field governs the
/// production/ordering path, not this fast-final gate. `c.quorum_floor_bps` DOES govern this gate
/// (wired 2026-07-11): it is the finality participation floor / safe-halt backstop, default 0.
/// Forward parity: when the on-VM
/// finalization mirror (🟡 `ON-VM-FINALIZATION.md`) is built, it must mirror THIS rule (PoW-out +
/// anti-concentration), not bare `finalizes_hybrid`.
pub fn finalizes(c: &Constitution, voters_for: &[Validator], all: &[Validator], now: u64) -> bool {
    finality::finalizes_pos_pom(
        voters_for,
        all,
        now,
        c.horizon,
        c.decay_pos,
        c.threshold_bps,
        c.quorum_floor_bps,
    )
}

/// The A4-accountable variant of [`finalizes`] — the same PoW-out + anti-concentration rule, run
/// through the equivocation guard (slash-before-count). `ballots` = the `(validator_id, proposal_id)`
/// pairs seen this epoch. Returns `(finalizes?, equivocator_ids)`; a double-signer's weight is stripped
/// from BOTH the supporting set and the basis before any weight is counted, so a tainted vote can never
/// contribute to finalization. With no double-vote in `ballots` this is identical to [`finalizes`] and
/// the id list is empty. The caller slashes the returned ids on its persistent validator set.
pub fn finalizes_guarded(
    c: &Constitution,
    voters_for: &[Validator],
    all: &[Validator],
    ballots: &[(u64, u64)],
    now: u64,
) -> (bool, Vec<u64>) {
    finality::finalizes_with_equivocation_guard(
        voters_for,
        all,
        ballots,
        now,
        c.horizon,
        c.decay_pos,
        c.threshold_bps,
        c.quorum_floor_bps,
    )
}

// ============ PoS+PoM finality gadget (T3 — PoW out of finality) ============
//
// Research T3 (RESEARCH-NETWORK-CONSENSUS.md) found a latent bug: the face-value 3-way sum counts
// PoW weight as final the instant it is mined, but PoW finality is probabilistic/reorgeable — so
// PoW lag becomes a finality-SAFETY vector. The production pattern (Casper-FFG / GRANDPA / Babylon /
// Decred) keeps the probabilistic layer OUT of the immediate finality weight. This module is the
// runtime-level fix; the 235-test core `consensus::finalizes_hybrid` rule is left intact and reused.
pub mod finality {
    use crate::consensus::{self, Mix, Validator};

    /// Finality mix — PoW REMOVED (it secures production / ordering / sybil-cost, never finality).
    /// PoS:PoM = 30:60 renormalized so the set sums to 1, so the 2/3 bar is 2/3 OF THE FAST-FINAL
    /// SET (PoS+PoM), not of a mixed-confidence global total. The mix weighs each side's SHARE of
    /// its own registered total ([`side_shares`]), never raw stake against raw standing, so capital
    /// holds exactly 1/3 of the finality vote once any contribution weight exists (all of it at
    /// genesis, when the contribution side is empty) at any denomination of either side.
    pub const FINALITY_MIX: Mix = Mix {
        pow: 0.0,
        pos: 1.0 / 3.0,
        pom: 2.0 / 3.0,
    };

    /// Anti-concentration floor (T3 + T11): each fast-final DIMENSION must independently supply at
    /// least this fraction (BPS) of its OWN dimension total for a checkpoint to finalize. This forces
    /// BOTH the objective capital axis (PoS) AND the subjective value axis (PoM) to participate, so
    /// PoM's 60% cannot unilaterally finalize — capital-orthogonality (T11) enforced in code. A
    /// CONSTITUTIONAL constant (physics/constitutional layer of the value-matrix governance, not
    /// governance-tunable).
    pub const MIN_DIM_BPS: u64 = 5000;

    fn dim_ok(weight_for: f64, weight_all: f64) -> bool {
        // a dimension absent from the whole set can't gate (avoids div-by-zero); otherwise the
        // voting weight in that dimension must clear MIN_DIM_BPS of the dimension's total.
        weight_all <= 0.0 || weight_for >= weight_all * MIN_DIM_BPS as f64 / 10_000.0
    }

    /// Per-side normalization (2026-10-21). Maps each validator in `set` to its SHARE of each
    /// fast-final side's total over `base` (the registered set the decision is taken against):
    /// `pos -> pos / pos_total`, `pom -> pom / pom_total`, 0 when that side's total is 0 (an empty
    /// side holds no weight, exactly as `dim_ok` lets it not gate). PoW is left as-is; the finality
    /// mix weighs it 0. Totals are taken BEFORE heartbeat decay or the vote leak, so decay shrinks a
    /// share and never re-inflates it.
    ///
    /// Why: the mix used to multiply raw stake (genesis 1000.0 per validator, `chainspec.rs`) by 1/3
    /// and raw novelty counts (`temporal_novelty`) by 2/3, so the balance between the sides was set
    /// by their units. With the test numbers contribution swamps stake as data accumulates and
    /// capital's share of the 2/3 bar runs toward 0; with stake counted in a smallest unit it would
    /// flip and capital would own the bar. Shares make the constitutional 1/3 : 2/3 hold at any
    /// denomination. Found 2026-10-21 while answering Boardy's falsifier ("publish the curve").
    pub fn side_shares(set: &[Validator], base: &[Validator]) -> Vec<Validator> {
        let pos_total: f64 = base.iter().map(|v| v.pos).sum();
        let pom_total: f64 = base.iter().map(|v| v.pom).sum();
        let share = |x: f64, total: f64| if total > 0.0 { x / total } else { 0.0 };
        set.iter()
            .map(|v| Validator { pos: share(v.pos, pos_total), pom: share(v.pom, pom_total), ..v.clone() })
            .collect()
    }

    /// Capital's share of the finality vote over the registered set `all`: the PoS part of the
    /// fast-final base weight, measured on [`side_shares`]. 1.0 at genesis (no contribution weight),
    /// exactly `FINALITY_MIX.pos / (FINALITY_MIX.pos + FINALITY_MIX.pom)` = 1/3 once both sides have
    /// weight, and 0.0 for an empty set. This is the curve to publish as the falsifier: it must fall
    /// from 1 to 1/3 as standing vests and never below, while capital's veto (`MIN_DIM_BPS` of stake)
    /// does not fall at all.
    pub fn capital_share(all: &[Validator]) -> f64 {
        let s = side_shares(all, all);
        let pos: f64 = s.iter().map(|v| v.pos * FINALITY_MIX.pos).sum();
        let total: f64 = s.iter().map(|v| consensus::base_weight(v, FINALITY_MIX)).sum();
        if total > 0.0 {
            pos / total
        } else {
            0.0
        }
    }

    /// Finalize a checkpoint on PoS+PoM only, with the anti-concentration rule. PoW is excluded by
    /// the mix; `now`/`horizon`/`decay_pos`/`threshold_bps` carry the usual liveness/threshold
    /// semantics. Returns true iff (1) PoS+PoM voting weight ≥ 2/3 of the fast-final set, with each
    /// side measured as a share of its own total ([`side_shares`]), AND (2) each of PoS and PoM
    /// independently clears the anti-concentration floor. With both sides present and no decay,
    /// (1) and (2) together are: `a + 2b >= 2`, `a >= 1/2`, `b >= 1/2`, where `a` and `b` are the
    /// voting fractions of stake and of standing.
    pub fn finalizes_pos_pom(
        voters_for: &[Validator],
        all: &[Validator],
        now: u64,
        horizon: u64,
        decay_pos: bool,
        threshold_bps: u64,
        quorum_floor_bps: u64,
    ) -> bool {
        // `quorum_floor_bps` (from `Constitution.quorum_floor_bps`) floors the finalization
        // denominator at that fraction of the FULL registered set's base weight, so a live set
        // that thins below the floor cannot finalize a minority among itself — it SAFE-HALTS
        // (no finality) instead of finalizing a checkpoint the absent majority never saw. This is
        // the load-bearing backstop for the deactivation composition (block-logistics §123):
        // withhold → stall ≤ grace → deactivated → finality resumes on the live set IFF it still
        // clears the floor, else safe halt. Default 0 ⇒ no floor ⇒ liveness-favoring historical
        // behavior (finalize on whoever is live). A SAFETY floor, kept a governed constant — never
        // a controller output — because a floor that reacts to participation is reflexively
        // gameable (an attacker induces the low-participation condition that lowers it).
        // The bar and the quorum floor are measured in side shares (the floor's base is then 1 with
        // both sides present, 1/3 at genesis); the per-side floor below reads raw weights, which is
        // already scale-free because it compares each side only with itself.
        if !consensus::finalizes_hybrid(
            &side_shares(voters_for, all),
            &side_shares(all, all),
            FINALITY_MIX,
            now,
            horizon,
            decay_pos,
            threshold_bps,
            quorum_floor_bps,
        ) {
            return false;
        }
        let pos_for: f64 = voters_for.iter().map(|v| v.pos).sum();
        let pos_all: f64 = all.iter().map(|v| v.pos).sum();
        let pom_for: f64 = voters_for.iter().map(|v| v.pom).sum();
        let pom_all: f64 = all.iter().map(|v| v.pom).sum();
        dim_ok(pos_for, pos_all) && dim_ok(pom_for, pom_all)
    }

    /// A4 accountable-safety — closes the code's own `[GAP]` "Lifecycle omitted: equivocation
    /// slashing" (`lib.rs`). An equivocator is a validator that supports two DISTINCT proposals in
    /// one epoch (a double-vote). `ballots` = the `(validator_id, proposal_id)` pairs seen this
    /// epoch. Deterministic (BTree-ordered ⇒ replicas agree on the same equivocator set). Reuses the
    /// A4 primitive [`consensus::is_equivocation`] as the single source of the double-vote rule.
    pub fn epoch_equivocators(ballots: &[(u64, u64)]) -> std::collections::BTreeSet<u64> {
        use std::collections::{BTreeMap, BTreeSet};
        let mut first_vote: BTreeMap<u64, u64> = BTreeMap::new();
        let mut equivocators: BTreeSet<u64> = BTreeSet::new();
        for &(validator, proposal) in ballots {
            match first_vote.get(&validator) {
                // a later ballot for a DIFFERENT proposal than this validator's first = equivocation.
                Some(&prev) => {
                    if consensus::is_equivocation(Some(prev), proposal) {
                        equivocators.insert(validator);
                    }
                }
                None => {
                    first_vote.insert(validator, proposal);
                }
            }
        }
        equivocators
    }

    /// Finalize WITH the A4 equivocation guard — **slash-before-count**. Every equivocator's weight is
    /// stripped from BOTH the supporting set AND the basis BEFORE any weight is summed, so a
    /// double-signer's tainted weight can never contribute to ANY proposal's finalization (the property
    /// bare [`finalizes_pos_pom`] — a stateless weight predicate with no vote history — structurally
    /// cannot provide). Returns `(finalizes?, equivocator_ids)`; the caller applies the stake slash
    /// ([`consensus::slash`]) to the equivocators on the persistent validator set (detection ⇒ the
    /// offending vote is void AND the offender is accountable). Additive: the existing gate is unchanged.
    #[allow(clippy::too_many_arguments)]
    pub fn finalizes_with_equivocation_guard(
        voters_for: &[Validator],
        all: &[Validator],
        ballots: &[(u64, u64)],
        now: u64,
        horizon: u64,
        decay_pos: bool,
        threshold_bps: u64,
        quorum_floor_bps: u64,
    ) -> (bool, Vec<u64>) {
        let equivocators = epoch_equivocators(ballots);
        // strip tainted weight before counting — from voters_for (their support is void) and from
        // `all` (their weight leaves the basis too, so the honest remainder decides on its own total).
        let strip = |set: &[Validator]| -> Vec<Validator> {
            set.iter().filter(|v| !equivocators.contains(&v.id)).cloned().collect()
        };
        let ok = finalizes_pos_pom(
            &strip(voters_for),
            &strip(all),
            now,
            horizon,
            decay_pos,
            threshold_bps,
            quorum_floor_bps,
        );
        (ok, equivocators.into_iter().collect())
    }

    // ============ Missed-finality-vote decay (inactivity-leak analog) ============
    //
    // The gap: heartbeat decay (`Constitution.horizon`, `consensus::effective_weight`) keys to
    // `last_heartbeat`, so a validator that stays ONLINE but withholds its finality vote keeps full
    // weight on the 2/3 bar, and a group holding more than a third of the combined weight can stall
    // finality indefinitely. Block production continues through any finality stall (production is
    // never gated on finality); what stalls is finality.
    //
    // The fix mirrors Ethereum's inactivity leak where it fits: it runs only while finality is
    // stalled, it shrinks the weight of whoever does not vote for this chain's checkpoint on the 2/3
    // bar until the voters clear it, and it resets when a checkpoint finalizes. It decays the
    // FINALITY VOTE, never the stake, the credit or the attribution record (decay the vote, not the
    // balance; silence costs the seat, not the stake, per the 2026-07-10 ruling in
    // `internal/DESIGN-block-logistics-mechanism.md`, section 8).
    //
    // It NEVER reaches the per-dimension floor (`dim_ok` keeps reading raw weights, exactly as
    // heartbeat decay never does). Ruling, Will 2026-10-20, provisional pending peer feedback: the
    // protocol cannot tell a captor stalling finality from an honest side vetoing it (both are "did
    // not vote"), and a leak that relaxed the floor let a gamed PoM plus a dust of capital finalize
    // once refusing honest capital had leaked out. So a refusal by more than half of a dimension
    // keeps a permanent veto: finality stalls, production continues, and the remedy is the social
    // fork that keeps credit and revokes evidenced captors' franchise (`SECURITY.md` section 5).

    /// Per-replica record of the current finality stall. `missed` holds each non-voter's net missed
    /// stalled rounds, capped at `leak_horizon` (so a returning voter needs at most `leak_horizon`
    /// voted rounds to regain full weight). BTree-keyed, integer-only: deterministic given the same
    /// sequence of rounds.
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct VoteLeak {
        /// consecutive finality rounds that ended without a finalized checkpoint.
        pub stall: u64,
        /// validator id -> net missed stalled rounds (absent = 0).
        pub missed: std::collections::BTreeMap<u64, u64>,
    }

    impl VoteLeak {
        /// Finality-weight retention of validator `id`: 1.0 when it has no missed score, falling
        /// linearly to 0.0 as the score reaches `leak_horizon` (the heartbeat-decay shape,
        /// [`consensus::retention`]). `leak_horizon == 0` gives 1.0 for everyone.
        pub fn retention(&self, id: u64, leak_horizon: u64) -> f64 {
            consensus::retention(self.missed.get(&id).copied().unwrap_or(0), leak_horizon)
        }

        /// Record one round. A finalized checkpoint ends the stall and clears every score (weight
        /// returns in full the moment finality does). Otherwise the stall grows by one and, past
        /// `grace` stalled rounds, every validator in `all` that is not in `voters_for` gains one
        /// missed round (capped at `leak_horizon`). A voter loses one (floor 0), so recovery while the
        /// stall lasts is gradual: a captor who votes only now and then still accrues net misses and
        /// cannot reset its score by voting once (the rotation the `leak_rotation_*` test exercises).
        pub fn record(
            &mut self,
            all: &[Validator],
            voters_for: &[Validator],
            finalized: bool,
            grace: u64,
            leak_horizon: u64,
        ) {
            if finalized {
                *self = VoteLeak::default();
                return;
            }
            self.stall += 1;
            let voted: std::collections::BTreeSet<u64> = voters_for.iter().map(|v| v.id).collect();
            for v in all {
                if voted.contains(&v.id) {
                    if let Some(m) = self.missed.get_mut(&v.id) {
                        *m = m.saturating_sub(1);
                    }
                } else if self.stall > grace {
                    let m = self.missed.entry(v.id).or_insert(0);
                    *m = (*m + 1).min(leak_horizon);
                }
            }
            self.missed.retain(|_, m| *m > 0);
        }

        /// The finality VIEW of `set`: each validator's weight inputs scaled by its retention. A
        /// retention of exactly 1.0 leaves the f64 inputs bit-identical. Stake (`staked_balance`)
        /// and heartbeat are carried through untouched.
        fn view(&self, set: &[Validator], leak_horizon: u64) -> Vec<Validator> {
            set.iter()
                .map(|v| {
                    let r = self.retention(v.id, leak_horizon);
                    Validator { pow: v.pow * r, pos: v.pos * r, pom: v.pom * r, ..v.clone() }
                })
                .collect()
        }
    }

    /// [`finalizes_pos_pom`] with the missed-finality-vote decay applied to the 2/3 bar only. The bar
    /// is measured on the leaked view of the side shares (shares taken against the unleaked totals,
    /// then leaked); the quorum floor stays anchored to the UNLEAKED registered base
    /// (so the leak re-bases on who is voting but cannot lower the safety backstop: below the floor
    /// finality still stalls); and the per-dimension floor reads RAW weights, untouched by the leak,
    /// so a refusal by more than half of either dimension keeps its veto.
    /// `leak_horizon == 0` routes straight to [`finalizes_pos_pom`].
    #[allow(clippy::too_many_arguments)]
    pub fn finalizes_pos_pom_leaking(
        voters_for: &[Validator],
        all: &[Validator],
        leak: &VoteLeak,
        leak_horizon: u64,
        now: u64,
        horizon: u64,
        decay_pos: bool,
        threshold_bps: u64,
        quorum_floor_bps: u64,
    ) -> bool {
        if leak_horizon == 0 {
            return finalizes_pos_pom(
                voters_for,
                all,
                now,
                horizon,
                decay_pos,
                threshold_bps,
                quorum_floor_bps,
            );
        }
        // Shares against the REGISTERED (unleaked) totals first, then the leak scales them. Never
        // renormalize after leaking: that would hand a leaked side its full share back.
        let (sv, sa) = (side_shares(voters_for, all), side_shares(all, all));
        let lv = leak.view(&sv, leak_horizon);
        let la = leak.view(&sa, leak_horizon);
        let registered_base: f64 = sa.iter().map(|v| consensus::base_weight(v, FINALITY_MIX)).sum();
        if !consensus::finalizes_hybrid_floor_on(
            &lv,
            &la,
            registered_base,
            FINALITY_MIX,
            now,
            horizon,
            decay_pos,
            threshold_bps,
            quorum_floor_bps,
        ) {
            return false;
        }
        // the per-dimension floor on RAW weights, exactly as in `finalizes_pos_pom`: the leak never
        // reaches the veto.
        let dims = |s: &[Validator]| s.iter().fold((0.0f64, 0.0f64), |(p, m), v| (p + v.pos, m + v.pom));
        let ((pos_for, pom_for), (pos_all, pom_all)) = (dims(voters_for), dims(all));
        dim_ok(pos_for, pos_all) && dim_ok(pom_for, pom_all)
    }
}

#[cfg(test)]
mod tests {
    use super::finality::{
        epoch_equivocators, finalizes_pos_pom, finalizes_with_equivocation_guard, FINALITY_MIX,
        MIN_DIM_BPS,
    };
    use super::{block_work, Block, Constitution, Node, TokenStandard, TokenTx, WORK_PER_BLOCK};
    use crate::commit_order::Committed;
    use crate::consensus::{Validator, TWO_THIRDS_BPS};
    use crate::tokens::fungible;
    use crate::{Cell, Script};

    fn v(id: u64, pow: f64, pos: f64, pom: f64) -> Validator {
        Validator {
            id,
            pow,
            pos,
            pom,
            last_heartbeat: 0,
            staked_balance: 0.0,
        }
    }

    // ---- Per-side normalization (2026-10-21): capital holds 1/3 of the finality vote at any unit ----

    /// Two capital-only validators splitting 100 stake `a : 100 - a` and two contributor-only
    /// validators splitting 100 standing `b : 100 - b`; the first of each votes. So `a` and `b` are
    /// the voting percentages of stake and of standing. `sp` / `sm` scale every stake / standing.
    fn split_decides(a: f64, b: f64, sp: f64, sm: f64) -> bool {
        let all = vec![
            v(1, 0.0, a * sp, 0.0),
            v(2, 0.0, (100.0 - a) * sp, 0.0),
            v(3, 0.0, 0.0, b * sm),
            v(4, 0.0, 0.0, (100.0 - b) * sm),
        ];
        let voters = vec![all[0].clone(), all[2].clone()];
        finalizes_pos_pom(&voters, &all, 0, 0, false, TWO_THIRDS_BPS, 0)
    }

    #[test]
    fn finality_region_is_a_plus_two_b_above_two_with_each_side_at_least_half() {
        // The documented region, with the real bar: weight_for >= 6667 bps of the set, which in side
        // shares is a/3 + 2b/3 >= 0.6667, i.e. a + 2b >= 2.0001 (in fractions), plus a >= 1/2 and
        // b >= 1/2. Exactly a + 2b = 2 sits a hair under 6667 bps and does NOT finalize, as an exact
        // 2/3 never did.
        let cases: &[(f64, f64, bool, &str)] = &[
            (100.0, 51.0, true, "all capital + just over half of standing finalizes"),
            (100.0, 50.0, false, "all capital + exactly half of standing = exactly 2/3, under 6667 bps"),
            (50.0, 76.0, true, "half of capital + just over 3/4 of standing finalizes"),
            (50.0, 75.0, false, "half of capital + exactly 3/4 = exactly 2/3, under 6667 bps"),
            (50.0, 50.0, false, "half + half does not"),
            (67.0, 67.0, true, "two thirds of each side finalizes"),
            (49.0, 100.0, false, "under half of capital: capital's veto holds"),
            (100.0, 49.0, false, "under half of standing: contributors' veto holds"),
            (100.0, 0.0, false, "capital alone never finalizes"),
            (0.0, 100.0, false, "contribution alone never finalizes"),
        ];
        for &(a, b, expect, why) in cases {
            assert_eq!(split_decides(a, b, 1.0, 1.0), expect, "{why} (a={a}, b={b})");
        }
    }

    #[test]
    fn finality_is_invariant_to_the_denomination_of_either_side() {
        // Re-denominating stake (e.g. into a smallest unit) or standing by 10^8 changes no outcome.
        // Before 2026-10-21 the mix weighed raw stake against raw standing, so it did.
        for a in [0.0, 30.0, 49.0, 50.0, 51.0, 67.0, 80.0, 100.0] {
            for b in [0.0, 30.0, 49.0, 50.0, 51.0, 67.0, 75.0, 76.0, 100.0] {
                let base = split_decides(a, b, 1.0, 1.0);
                assert_eq!(split_decides(a, b, 1e8, 1.0), base, "stake x 1e8 flipped a={a} b={b}");
                assert_eq!(split_decides(a, b, 1.0, 1e8), base, "standing x 1e8 flipped a={a} b={b}");
                assert_eq!(split_decides(a, b, 1e8, 1e-8), base, "both rescaled flipped a={a} b={b}");
            }
        }
        // Mixed validators (each holding both), with heartbeat decay on and off, every prefix voting.
        let mut all = vec![
            v(0, 0.0, 1000.0, 3.0),
            v(1, 0.0, 1000.0, 41.0),
            v(2, 0.0, 250.0, 17.0),
            v(3, 0.0, 4000.0, 0.0),
            v(4, 0.0, 10.0, 90.0),
        ];
        for (i, x) in all.iter_mut().enumerate() {
            x.last_heartbeat = 10 * i as u64;
        }
        let scaled = |sp: f64, sm: f64| -> Vec<Validator> {
            all.iter().map(|x| Validator { pos: x.pos * sp, pom: x.pom * sm, ..x.clone() }).collect()
        };
        for (sp, sm) in [(1e8, 1.0), (1.0, 1e8)] {
            let big = scaled(sp, sm);
            for k in 1..=all.len() {
                for decay in [false, true] {
                    for now in [0u64, 20, 60, 200] {
                        let base = finalizes_pos_pom(&all[..k], &all, now, 100, decay, TWO_THIRDS_BPS, 0);
                        let got = finalizes_pos_pom(&big[..k], &big, now, 100, decay, TWO_THIRDS_BPS, 0);
                        assert_eq!(got, base, "rescale ({sp},{sm}) flipped k={k} decay={decay} now={now}");
                    }
                }
            }
        }
    }

    #[test]
    fn capital_share_is_one_at_genesis_and_exactly_a_third_once_contributors_exist() {
        use super::finality::capital_share;
        // Genesis: a bonded stake set, no contribution weight yet (chainspec stakes 1000.0).
        let genesis = vec![v(0, 0.0, 1000.0, 0.0), v(1, 0.0, 1000.0, 0.0), v(2, 0.0, 1000.0, 0.0)];
        assert!((capital_share(&genesis) - 1.0).abs() < 1e-12, "genesis: capital is the whole vote");
        // One contributor with a single novelty point already moves it to a third, and no amount of
        // stake moves it back up.
        let mut with_one = genesis.clone();
        with_one.push(v(3, 0.0, 0.0, 1.0));
        assert!((capital_share(&with_one) - 1.0 / 3.0).abs() < 1e-12, "a third once contributors exist");
        let whale: Vec<Validator> =
            with_one.iter().map(|x| Validator { pos: x.pos * 1e12, ..x.clone() }).collect();
        assert!((capital_share(&whale) - 1.0 / 3.0).abs() < 1e-12, "more stake buys no more of the vote");
        let flood: Vec<Validator> =
            with_one.iter().map(|x| Validator { pom: x.pom * 1e12, ..x.clone() }).collect();
        assert!((capital_share(&flood) - 1.0 / 3.0).abs() < 1e-12, "more standing takes none of capital's");
        assert_eq!(capital_share(&[]), 0.0, "empty set: no vote at all");
    }

    #[test]
    fn genesis_finality_is_stake_alone_and_needs_more_than_two_thirds_of_it() {
        // No contribution weight: the empty side can't gate (dim_ok) and holds no share, so the bar
        // is 6667 bps of stake, exactly as before normalization.
        let four: Vec<Validator> = (0..4).map(|i| v(i, 0.0, 1000.0, 0.0)).collect();
        assert!(finalizes_pos_pom(&four[..3], &four, 0, 0, false, TWO_THIRDS_BPS, 0), "3 of 4 stake finalizes");
        assert!(!finalizes_pos_pom(&four[..2], &four, 0, 0, false, TWO_THIRDS_BPS, 0), "half of stake does not");
        let three: Vec<Validator> = (0..3).map(|i| v(i, 0.0, 1000.0, 0.0)).collect();
        assert!(
            !finalizes_pos_pom(&three[..2], &three, 0, 0, false, TWO_THIRDS_BPS, 0),
            "exactly 2/3 of stake sits under 6667 bps"
        );
    }

    #[test]
    fn leak_path_is_invariant_to_denomination_and_normalizes_before_leaking() {
        use super::finality::{finalizes_pos_pom_leaking, VoteLeak};
        // Capital and contribution both split; a withholding minority on each side carries missed
        // scores. Shares are taken against the UNLEAKED totals, so rescaling either side changes no
        // outcome at any leak depth.
        let all = vec![
            v(0, 0.0, 600.0, 0.0),
            v(1, 0.0, 400.0, 0.0),
            v(2, 0.0, 0.0, 55.0),
            v(3, 0.0, 0.0, 45.0),
        ];
        let voters = vec![all[0].clone(), all[2].clone()];
        let scale = |set: &[Validator], sp: f64, sm: f64| -> Vec<Validator> {
            set.iter().map(|x| Validator { pos: x.pos * sp, pom: x.pom * sm, ..x.clone() }).collect()
        };
        let horizon = 10u64;
        let mut saw = (false, false);
        for missed in 0..=horizon {
            let mut leak = VoteLeak::default();
            leak.stall = missed + 2;
            leak.missed.insert(1, missed);
            leak.missed.insert(3, missed);
            let base = finalizes_pos_pom_leaking(&voters, &all, &leak, horizon, 0, 0, false, TWO_THIRDS_BPS, 0);
            for (sp, sm) in [(1e8, 1.0), (1.0, 1e8)] {
                let got = finalizes_pos_pom_leaking(
                    &scale(&voters, sp, sm),
                    &scale(&all, sp, sm),
                    &leak,
                    horizon,
                    0,
                    0,
                    false,
                    TWO_THIRDS_BPS,
                    0,
                );
                assert_eq!(got, base, "leak path rescale ({sp},{sm}) flipped at missed={missed}");
            }
            if base {
                saw.1 = true;
            } else {
                saw.0 = true;
            }
        }
        // 60% of stake + 55% of standing is 0.2 + 0.3667 = 0.5667 of the set: stalled unleaked; the
        // leak shrinks the withholders until the voters clear the bar. Both regimes are exercised.
        assert!(saw.0 && saw.1, "sweep must cover both a stall and its resumption, got {saw:?}");
    }

    // ---- A4 accountable safety: equivocation guard (slash-before-count) — closes the [GAP] ----

    #[test]
    fn equivocation_guard_excludes_tainted_weight_and_reports_the_double_voter() {
        // A validator supporting TWO different proposals in one epoch is an equivocator; its weight
        // must be void for finalization (slash-before-count) and it must be reported so its stake is
        // slashed. Balanced validators (pos==pom) so every check reduces to a clean weight fraction.
        // Cohort: v0 is the PIVOTAL big validator (weight 200); v1,v2 weigh 100 each ⇒ total 400.
        let bal = |id, w: f64| Validator {
            id,
            pow: 0.0,
            pos: w,
            pom: w,
            last_heartbeat: 0,
            staked_balance: w,
        };
        let all = vec![bal(0, 200.0), bal(1, 100.0), bal(2, 100.0)];
        let for_7 = vec![all[0].clone(), all[1].clone()]; // v0 (200) + v1 (100) support proposal 7 = 300/400

        // HONEST baseline: v0 and v1 each vote ONLY for 7 ⇒ 300 of 400 = 75% ≥ 2/3 ⇒ finalizes.
        let honest = vec![(0u64, 7u64), (1u64, 7u64)];
        let (ok, eq) =
            finalizes_with_equivocation_guard(&for_7, &all, &honest, 1, 0, false, TWO_THIRDS_BPS, 0);
        assert!(ok, "honest support (300 of 400 = 75%) finalizes");
        assert!(eq.is_empty(), "no equivocators in the honest epoch");

        // ATTACK: the PIVOTAL v0 ALSO casts a conflicting vote for proposal 8 ⇒ it equivocates and is
        // stripped BEFORE counting ⇒ only v1 (100) genuinely supports 7, out of the honest remainder
        // {v1,v2}=200 ⇒ 50% < 2/3 ⇒ NOT final. Its tainted 200 could not carry the proposal.
        let attack = vec![(0u64, 7u64), (1u64, 7u64), (0u64, 8u64)];
        let (ok2, eq2) =
            finalizes_with_equivocation_guard(&for_7, &all, &attack, 1, 0, false, TWO_THIRDS_BPS, 0);
        assert!(!ok2, "an equivocator's tainted weight cannot finalize (slash-before-count)");
        assert_eq!(eq2, vec![0], "the double-voter is reported for slashing");

        // ANTI-THEATER: WITHOUT the guard the SAME support (300 of 400) finalizes — so the strip is
        // what changed the outcome, not a coincidence of the cohort.
        assert!(
            finalizes_pos_pom(&for_7, &all, 1, 0, false, TWO_THIRDS_BPS, 0),
            "control: the same support finalizes when the equivocator is NOT stripped"
        );

        // ACCOUNTABILITY: a reported equivocator is slashable to zero (composes with A5), so the
        // lifecycle is detect -> void the vote -> slash the offender, not detection alone.
        let mut offender = all[0].clone();
        crate::consensus::slash(&mut offender, 200.0);
        assert_eq!(offender.staked_balance, 0.0, "reported equivocator slashed to zero stake");
        assert_eq!(offender.pom, 0.0, "and its franchise is revoked");

        // determinism: the equivocator set is BTree-ordered ⇒ identical across replicas/runs.
        assert_eq!(epoch_equivocators(&attack).into_iter().collect::<Vec<_>>(), vec![0]);
    }

    // ---- resource-DoS bound A: bounded mempool admission cap ----

    #[test]
    fn resource_dos_flood_is_bounded_by_mempool_cap() {
        // A flood of cheap, well-formed-but-worthless proposals cannot grow the mempool
        // past the constitutional cap. This is the deterministic, economics-independent
        // ceiling on mempool memory + downstream per-proposal compute (resource-DoS bound
        // A; see docs/RESOURCE-DOS-BOUNDING.md). The economic gate already makes the flood
        // unprofitable (it scores 0); this bounds the RESOURCE to evaluate it.
        let mk = |i: u64| {
            (
                Cell {
                    id: i,
                    lock: Script {
                        code_hash: [0u8; 32],
                        args: vec![i as u8],
                    },
                    type_script: Script {
                        code_hash: [1u8; 32],
                        args: b"flooder".to_vec(),
                    },
                    parent: None,
                    timestamp: i,
                    data: vec![i as u8; 8], // distinct, well-formed payloads
                },
                Committed {
                    height: 1,
                    secret: [0u8; 32],
                },
            )
        };

        // Capped pool: the first `max_mempool` proposals admit, every one after is rejected.
        let con = Constitution {
            max_mempool: 4,
            ..Constitution::default()
        };
        let mut node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], con);
        let admitted = (0..100u64)
            .filter(|&i| {
                let (c, co) = mk(i);
                node.submit(c, co)
            })
            .count();
        assert_eq!(admitted, 4, "exactly `max_mempool` proposals admitted out of 100 offered");
        assert_eq!(
            node.mempool.len(),
            4,
            "mempool memory bounded by the cap, not by attacker volume"
        );

        // ANTI-THEATER (break-on-purpose): lift the cap and the SAME flood all admits, so
        // the cap is genuinely what bounds it — not a coincidental limit in the harness.
        let uncapped = Constitution {
            max_mempool: usize::MAX,
            ..Constitution::default()
        };
        let mut open = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], uncapped);
        let open_admitted = (0..100u64)
            .filter(|&i| {
                let (c, co) = mk(i);
                open.submit(c, co)
            })
            .count();
        assert_eq!(
            open_admitted, 100,
            "uncapped pool admits the whole flood — the cap is what bounds it"
        );
    }

    // ---- block-level token-conservation gate (gap #4) ----

    fn ft_cell(issuer: &[u8], owner: &[u8], amt: u128) -> Cell {
        Cell {
            id: 0,
            lock: Script {
                code_hash: [0u8; 32],
                args: owner.to_vec(),
            },
            type_script: Script {
                code_hash: [20u8; 32],
                args: issuer.to_vec(),
            },
            parent: None,
            timestamp: 0,
            data: fungible::encode(amt),
        }
    }

    // ---- canonical tx-digest serializer (deploy-independent grain of the lock-sig mile) ----

    /// A token tx with UNSORTED inputs/outputs (ids 3,1 and 2,4) and distinct content, so the
    /// presentation-invariance and value-sensitivity properties are non-vacuous.
    fn sample_tx() -> TokenTx {
        let cell = |id: u64, owner: &[u8], data: Vec<u8>| Cell {
            id,
            lock: Script {
                code_hash: [0u8; 32],
                args: owner.to_vec(),
            },
            type_script: Script {
                code_hash: [20u8; 32],
                args: vec![7],
            },
            parent: None,
            timestamp: 0,
            data,
        };
        TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: vec![7],
            inputs: vec![cell(3, b"alice", vec![1, 2]), cell(1, b"bob", vec![3])],
            outputs: vec![cell(2, b"carol", vec![4]), cell(4, b"dave", vec![5, 6])],
        }
    }

    #[test]
    fn tx_digest_is_deterministic() {
        let tx = sample_tx();
        let d = tx.digest();
        for _ in 0..16 {
            assert_eq!(tx.digest(), d, "same tx must hash bit-identically every time");
        }
        assert_eq!(tx.clone().digest(), d, "a clone hashes identically");
    }

    #[test]
    fn tx_digest_is_invariant_to_input_output_presentation() {
        let tx = sample_tx();
        let mut shuffled = tx.clone();
        shuffled.inputs.reverse();
        shuffled.outputs.reverse();
        assert_eq!(
            tx.digest(),
            shuffled.digest(),
            "canonical sort => presentation order of inputs/outputs does not change the digest"
        );
    }

    #[test]
    fn tx_digest_changes_iff_value_changes() {
        let base = sample_tx();
        let d = base.digest();
        assert_eq!(base.clone().digest(), d, "a no-op clone must not change the digest");
        // each load-bearing field, flipped one at a time, must move the digest:
        let mut t = base.clone();
        t.inputs[0].data = vec![9, 9, 9];
        assert_ne!(t.digest(), d, "an input's data is signed");
        let mut t = base.clone();
        t.inputs[0].lock.args = vec![42];
        assert_ne!(t.digest(), d, "an input's owner (lock.args) is signed");
        let mut t = base.clone();
        t.outputs[0].data = vec![1];
        assert_ne!(t.digest(), d, "an output's data is signed");
        let mut t = base.clone();
        t.args = vec![100];
        assert_ne!(t.digest(), d, "the tx issuer (args) is signed");
        let mut t = base.clone();
        t.standard = TokenStandard::Nft;
        assert_ne!(t.digest(), d, "the token standard is signed");
        let mut t = base.clone();
        t.inputs[0].id = 999;
        assert_ne!(t.digest(), d, "an input's id is signed");
    }

    #[test]
    fn tx_digest_no_field_boundary_collision() {
        // type_script.args and data are ADJACENT in serialize_cell. Without length-prefixing,
        // (ts_args=[1], data=[2,3]) and (ts_args=[1,2], data=[3]) both serialize to the run
        // [1,2,3] and collide. Length prefixes make them distinct — this proves `put` is
        // load-bearing (break-on-purpose: stripping the prefix reds THIS test).
        let mk = |ts_args: Vec<u8>, data: Vec<u8>| TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [5u8; 32],
            args: vec![9],
            inputs: vec![],
            outputs: vec![Cell {
                id: 1,
                lock: Script {
                    code_hash: [0u8; 32],
                    args: vec![],
                },
                type_script: Script {
                    code_hash: [5u8; 32],
                    args: ts_args,
                },
                parent: None,
                timestamp: 0,
                data,
            }],
        };
        let a = mk(vec![1], vec![2, 3]);
        let b = mk(vec![1, 2], vec![3]);
        assert_ne!(
            a.digest(),
            b.digest(),
            "length-prefixing is load-bearing: differing field splits must not collide"
        );
    }

    #[test]
    fn spend_authorization_inert_with_binding_off_but_rejects_presented_unverifiable_auth() {
        // existence->control SHAPE (DESIGN-locksig-binding.md step 2), gated by `control_binding`.
        let tx = sample_tx();
        let d = tx.digest();
        let input = &tx.inputs[0];
        // binding off: an absent (sentinel) auth authorizes (inert; flows unchanged).
        assert!(
            TokenTx::spend_is_authorized(input, &[], &d, false),
            "an absent (sentinel) auth is inert-authorized while control binding is off"
        );
        // binding on: the same absent auth no longer authorizes. This is the whole switch.
        assert!(
            !TokenTx::spend_is_authorized(input, &[], &d, true),
            "with control binding on, an absent auth is not an authorization"
        );
        // a PRESENTED garbage auth fails REAL verification either way (a 3-byte blob is not a Lamport sig).
        for binding in [false, true] {
            assert!(
                !TokenTx::spend_is_authorized(input, &[1, 2, 3], &d, binding),
                "a malformed presented signature is not an authorization (binding {binding})"
            );
        }
    }

    #[test]
    fn existence_binds_amount_no_value_forgery_from_an_inflated_input() {
        // CLOSES a value-forgery hole a critical-qa pass found: `is_valid_in_ledger` once keyed
        // existence on `(id, lock, type_script)` only, NOT `data`. `data` carries the fungible
        // amount, and `is_valid`'s conservation trusts the producer-supplied input amount — so an
        // attacker owning ONE small live cell could present an input with the same identity but an
        // INFLATED amount and conserve the lie into a finalized block.
        let (mut node, block) = node_and_carrier_block();
        // alice REALLY owns just 6 USD (a finalized live token cell).
        node.ledger.token_cells.push(ft_cell(b"USD", b"alice", 6));
        // she presents an input with the SAME identity (id 0, lock alice, type USD) but a
        // LIED-ABOUT amount of 1000, transferring 1000 to bob (1000->1000 conserves).
        let inflate = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"alice", 1000)],
            outputs: vec![ft_cell(b"USD", b"bob", 1000)],
        };
        assert!(
            !node.validate(&block.clone().with_token_txs(vec![inflate])),
            "VALUE FORGERY: spent 1000 while owning 6 — existence must bind the amount (data)"
        );
        // and the HONEST spend of the real 6-cell still validates — binding data rejects only the lie.
        let honest = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"alice", 6)],
            outputs: vec![ft_cell(b"USD", b"bob", 6)],
        };
        assert!(
            node.validate(&block.with_token_txs(vec![honest])),
            "binding data over-rejected: alice's real 6-cell spend must still validate"
        );
    }

    #[test]
    fn ledger_spend_path_consults_authorization_gate() {
        // The existence->control gate is WIRED into `is_valid_in_ledger` (DESIGN-locksig-binding.md
        // step 3), not merely unit-tested in isolation: an honest spend with an EMPTY (sentinel) auth
        // is inert-authorized and validates; the SAME spend carrying a PRESENTED, unverifiable auth is
        // rejected pre-deploy. This pins the call-site LIVE through the real block-validation path.
        let (mut node, block) = node_and_carrier_block();
        node.ledger.token_cells.push(ft_cell(b"USD", b"alice", 6));
        let mk = |auths: Vec<Vec<u8>>| TokenTx {
            standard: TokenStandard::Fungible,
            auths,
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"alice", 6)],
            outputs: vec![ft_cell(b"USD", b"bob", 6)],
        };
        // sentinel (empty auths) => inert-authorized => the honest spend validates (flows unchanged).
        assert!(
            node.validate(&block.clone().with_token_txs(vec![mk(vec![])])),
            "sentinel-auth spend must validate: the inert path leaves existing flows unchanged"
        );
        // a presented garbage auth on the real input => fails real verification THROUGH the wired path.
        assert!(
            !node.validate(&block.with_token_txs(vec![mk(vec![vec![9, 9, 9]])])),
            "WIRED gate: a malformed presented signature must be rejected by is_valid_in_ledger"
        );
    }

    #[test]
    fn lamport_pq_signature_roundtrips_and_rejects_forgery() {
        // The post-quantum (hash-based) one-time verifier in isolation.
        let seed = [7u8; 32];
        let root = super::lamport::keygen_root(&seed);
        let msg = [42u8; 32];
        let sig = super::lamport::sign(&seed, &msg);
        assert!(super::lamport::verify(&root, &msg, &sig), "honest one-time signature verifies");
        // WRONG MESSAGE — a signature over `msg` must not transfer to a different digest (no replay).
        let other_msg = [43u8; 32];
        assert!(!super::lamport::verify(&root, &other_msg, &sig), "sig does not transfer to another message");
        // WRONG KEY — a signature under one key must not verify under a different owner's root.
        let other_root = super::lamport::keygen_root(&[8u8; 32]);
        assert!(!super::lamport::verify(&other_root, &msg, &sig), "sig under one key fails under another");
        // TAMPERED — flipping any signature byte breaks it.
        let mut tampered = sig.clone();
        tampered[100] ^= 0xff;
        assert!(!super::lamport::verify(&root, &msg, &tampered), "a tampered signature is rejected");
        // MALFORMED LENGTH — a truncated blob is not a signature.
        assert!(!super::lamport::verify(&root, &msg, &sig[..sig.len() - 1]), "a wrong-length blob is rejected");
    }

    #[test]
    fn spend_path_authorizes_a_valid_pq_signature_and_rejects_a_wrong_key() {
        // existence→CONTROL closed CRYPTOGRAPHICALLY through the live block-validation path: a real
        // finalized cell can be NAMED by anyone (existence), but only the holder of the lock's one-time
        // key can MOVE it. Closes the (o) orthogonal residual — "spending another owner's real cell
        // still validates" — with a post-quantum signature.
        let seed = [3u8; 32];
        let root = super::lamport::keygen_root(&seed); // alice's PQ public key = her cell's lock.args
        let (mut node, block) = node_and_carrier_block();
        let alice_cell = ft_cell(b"USD", &root, 6);
        node.ledger.token_cells.push(alice_cell.clone());

        let unsigned = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![alice_cell.clone()],
            outputs: vec![ft_cell(b"USD", b"bob", 6)],
        };
        let digest = unsigned.digest(); // the bytes the owner signs (auth-independent — auths are not in the digest)
        let good = super::lamport::sign(&seed, &digest);
        let wrong_key = super::lamport::sign(&[9u8; 32], &digest); // a different key over the SAME movement

        assert!(
            node.validate(&block.clone().with_token_txs(vec![TokenTx { auths: vec![good], ..unsigned.clone() }])),
            "a valid PQ owner-signature authorizes the spend through is_valid_in_ledger"
        );
        assert!(
            !node.validate(&block.with_token_txs(vec![TokenTx { auths: vec![wrong_key], ..unsigned }])),
            "a signature under a DIFFERENT key cannot move alice's cell — existence != control"
        );
    }

    /// A fresh node and a structurally-valid one-cell carrier block at height 1, so the only
    /// thing a token tx can flip in `validate` is the conservation gate itself.
    fn node_and_carrier_block() -> (Node, Block) {
        let node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        let c = Cell {
            id: 1,
            lock: Script {
                code_hash: [0u8; 32],
                args: b"al".to_vec(),
            },
            type_script: Script {
                code_hash: [1u8; 32],
                args: b"alice".to_vec(),
            },
            parent: None,
            timestamp: 1,
            data: b"the quick brown fox jumps over".to_vec(),
        };
        let block = Block::assemble(
            1,
            &[(
                c,
                Committed {
                    height: 1,
                    secret: [11u8; 32],
                },
            )],
        );
        (node, block)
    }

    #[test]
    fn block_with_unauthorized_mint_is_rejected() {
        let (node, block) = node_and_carrier_block();
        // carrier block alone (no token movement) is valid.
        assert!(node.validate(&block));
        // alice (NOT the issuer "USD") tries to inflate supply 10 -> 11 from a cell she owns.
        let inflate = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"alice", 10)],
            outputs: vec![ft_cell(b"USD", b"alice", 11)],
        };
        assert!(!inflate.is_valid(), "non-issuer inflation must be invalid");
        let bad = block.with_token_txs(vec![inflate]);
        assert!(
            !node.validate(&bad),
            "honest node finalized a block carrying a non-conserving token tx"
        );
    }

    #[test]
    fn block_with_conserving_transfer_validates() {
        let (mut node, block) = node_and_carrier_block();
        // the spent input must be a REAL live cell — a transfer cannot conserve from a phantom.
        node.ledger.token_cells.push(ft_cell(b"USD", b"alice", 10));
        // 10 -> 7 + 3: a pure split, conserves supply (no mint authority needed).
        let split = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"alice", 10)],
            outputs: vec![ft_cell(b"USD", b"alice", 7), ft_cell(b"USD", b"bob", 3)],
        };
        assert!(split.is_valid());
        assert!(node.validate(&block.with_token_txs(vec![split])));
    }

    // ---- mint authority is DERIVED, not self-declared (8th attacker-input site) ----

    #[test]
    fn mint_authority_cannot_be_self_declared() {
        let (node, block) = node_and_carrier_block();
        let code = [20u8; 32];
        // mallory mints 1000 USD from nothing, controlling no USD authority cell.
        let forge = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: code,
            args: b"USD".to_vec(),
            inputs: vec![],
            outputs: vec![ft_cell(b"USD", b"mallory", 1000)],
        };
        // vector premise: the raw primitive WOULD authorize the mint if handed a self-declared
        // minter equal to the issuer — i.e. the danger is real if the runtime trusted a free field.
        assert!(
            fungible::mint_or_conserve(&forge.inputs, &forge.outputs, &code, b"USD", b"USD"),
            "premise: the primitive trusts whatever minter it is handed"
        );
        // but the runtime DERIVES the minter from issuer-controlled inputs, so the forge fails:
        // there is no self-declared minter channel to set.
        assert!(
            !forge.is_valid(),
            "self-declared mint authority accepted — 8th attacker-input site open"
        );
        assert!(!node.validate(&block.with_token_txs(vec![forge])));
    }

    #[test]
    fn issuer_mints_by_spending_its_authority_cell() {
        let (mut node, block) = node_and_carrier_block();
        let code = [20u8; 32];
        // the authority cell the issuer spends must be a REAL live cell it controls.
        node.ledger.token_cells.push(ft_cell(b"USD", b"USD", 0));
        // the issuer USD spends an authority cell it controls (a USD-token cell it OWNS:
        // type_script.args == lock.args == "USD"), and mints 1000 to alice.
        let mint = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: code,
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"USD", 0)],
            outputs: vec![ft_cell(b"USD", b"alice", 1000)],
        };
        assert!(
            mint.is_valid(),
            "issuer spending its own authority cell cannot mint"
        );
        assert!(node.validate(&block.with_token_txs(vec![mint])));
    }

    #[test]
    fn fabricated_authority_cell_is_rejected_by_ledger_existence() {
        // CLOSES the residual the prior tick pinned. The (f)/(g) derived-minter fix relocated
        // mint-authority trust to the AUTHENTICITY of a consumed authority input, but the pure gate
        // alone cannot tell a real authority cell from one an attacker FABRICATED (right shape,
        // owner == issuer) and dropped into `inputs`. The ledger-existence check closes it: an input
        // that was never finalized into the live set can never enter `inputs`.
        let (mut node, block) = node_and_carrier_block();
        let code = [20u8; 32];
        // mallory fabricates a USD authority cell (owner == issuer == "USD") she does NOT control,
        // then mints 1000 to herself.
        let fabricated_authority = ft_cell(b"USD", b"USD", 0);
        let mint = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: code,
            args: b"USD".to_vec(),
            inputs: vec![fabricated_authority.clone()],
            outputs: vec![ft_cell(b"USD", b"mallory", 1000)],
        };
        // the PURE gate still accepts it — the residual lives exactly here, one layer down ...
        assert!(
            mint.is_valid(),
            "pure gate alone cannot distinguish a fabricated authority input from a real one"
        );
        // ... and the LEDGER-AWARE gate rejects it: no such cell was ever finalized.
        assert!(
            !mint.is_valid_in_ledger(&node.ledger.token_cells, false),
            "fabricated authority input passed the ledger-existence check"
        );
        assert!(
            !node.validate(&block.clone().with_token_txs(vec![mint.clone()])),
            "honest node finalized a mint backed by a fabricated authority cell"
        );
        // and the legitimate path is preserved: once the issuer REALLY controls a finalized
        // authority cell, the identical mint validates — existence was the whole difference.
        node.ledger.token_cells.push(fabricated_authority);
        assert!(node.validate(&block.with_token_txs(vec![mint])));
    }

    // ---- input single-use: no double-spend within OR across blocks (the (i) closure) ----
    // The (h) existence fix proved every consumed input EXISTS as a live finalized cell, but
    // `apply` only APPENDED cells and never RETIRED a consumed one, so a REAL authority cell
    // passed existence and could be spent repeatedly. These pin both scopes.

    #[test]
    fn same_authority_spent_twice_in_one_block_is_rejected() {
        let (mut node, block) = node_and_carrier_block();
        let code = [20u8; 32];
        // exactly ONE real authority cell exists.
        node.ledger.token_cells.push(ft_cell(b"USD", b"USD", 0));
        let mint_to = |to: &'static [u8]| TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: code,
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"USD", 0)],
            outputs: vec![ft_cell(b"USD", to, 1000)],
        };
        let m1 = mint_to(b"alice");
        let m2 = mint_to(b"bob");
        // each tx ALONE is ledger-valid — the authority cell really exists ...
        assert!(m1.is_valid_in_ledger(&node.ledger.token_cells, false));
        assert!(m2.is_valid_in_ledger(&node.ledger.token_cells, false));
        // ... but spending that SAME authority identity twice in one block is a double-spend.
        assert!(
            !node.validate(&block.with_token_txs(vec![m1, m2])),
            "the same authority cell was spent twice in one block (within-block double-spend)"
        );
    }

    #[test]
    fn spend_then_respend_across_blocks_is_rejected() {
        let (mut node, block1) = node_and_carrier_block();
        let code = [20u8; 32];
        node.ledger.token_cells.push(ft_cell(b"USD", b"USD", 0));
        let mint = || TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: code,
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"USD", 0)],
            outputs: vec![ft_cell(b"USD", b"alice", 1000)],
        };
        // block 1 spends the authority cell — valid — then is applied, retiring it.
        let b1 = block1.with_token_txs(vec![mint()]);
        assert!(
            node.validate(&b1),
            "first spend of a live authority cell must be valid"
        );
        node.apply(&b1);

        // a height-2 carrier block re-spending the SAME authority cell: it was retired by apply,
        // so the existence check now fails — no respend across blocks.
        let c2 = Cell {
            id: 2,
            lock: Script {
                code_hash: [0u8; 32],
                args: b"al".to_vec(),
            },
            type_script: Script {
                code_hash: [1u8; 32],
                args: b"alice".to_vec(),
            },
            parent: None,
            timestamp: 2,
            data: b"a distinct second-block attribution payload".to_vec(),
        };
        let carrier2 = Block::assemble(
            2,
            &[(
                c2,
                Committed {
                    height: 2,
                    secret: [22u8; 32],
                },
            )],
        );
        let b2 = carrier2.with_token_txs(vec![mint()]);
        assert!(
            !node.validate(&b2),
            "an already-spent authority cell was respent in a later block (cross-block double-spend)"
        );
    }

    #[test]
    fn distinct_inputs_each_spent_once_still_validate() {
        // single-use rejects REUSE of one identity, never DISTINCT inputs. A block carrying a USD
        // mint (spends the USD authority cell) AND a conserving EUR transfer (spends alice's EUR
        // cell) consumes two different identities — both must validate (no over-rejection).
        let (mut node, block) = node_and_carrier_block();
        let code = [20u8; 32];
        node.ledger.token_cells.push(ft_cell(b"USD", b"USD", 0));
        node.ledger.token_cells.push(ft_cell(b"EUR", b"alice", 10));
        let usd_mint = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: code,
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"USD", 0)],
            outputs: vec![ft_cell(b"USD", b"alice", 1000)],
        };
        let eur_xfer = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: code,
            args: b"EUR".to_vec(),
            inputs: vec![ft_cell(b"EUR", b"alice", 10)],
            outputs: vec![ft_cell(b"EUR", b"alice", 4), ft_cell(b"EUR", b"bob", 6)],
        };
        assert!(usd_mint.is_valid() && eur_xfer.is_valid());
        assert!(
            node.validate(&block.with_token_txs(vec![usd_mint, eur_xfer])),
            "two txs spending DISTINCT inputs must both validate — single-use rejects reuse, not distinctness"
        );
    }

    #[test]
    fn existence_and_single_use_compose() {
        // the (h) existence gate and the (i) single-use gate are BOTH live in `validate` and
        // independent: neither masks the other.
        let (mut node, block) = node_and_carrier_block();
        let code = [20u8; 32];
        node.ledger.token_cells.push(ft_cell(b"USD", b"USD", 0)); // the ONE real authority cell
        let real_spend = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: code,
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"USD", 0)],
            outputs: vec![ft_cell(b"USD", b"alice", 1000)],
        };
        // a fabricated EUR authority cell that was never finalized into the ledger.
        let fabricated = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: code,
            args: b"EUR".to_vec(),
            inputs: vec![ft_cell(b"EUR", b"EUR", 0)],
            outputs: vec![ft_cell(b"EUR", b"mallory", 1000)],
        };
        // real spend alongside a fabricated input ⇒ rejected by EXISTENCE (h).
        assert!(
            !node.validate(&block.clone().with_token_txs(vec![real_spend.clone(), fabricated])),
            "a fabricated input rode along beside a real spend (existence gate)"
        );
        // the SAME real authority spent twice ⇒ rejected by SINGLE-USE (i).
        assert!(
            !node.validate(&block.with_token_txs(vec![real_spend.clone(), real_spend])),
            "a real authority cell was double-spent (single-use gate)"
        );
    }

    // ---- token-state persistence: outputs become spendable, enabling multi-hop flow ----
    // Before this tick `apply` retired consumed inputs but NEVER persisted `tx.outputs`, so every
    // output was a dead end — a recipient could not spend what it received. Outputs now land in the
    // SEPARATE `token_cells` set; existence resolves there; `cells`/index/`pom` stay token-blind.

    /// A non-empty carrier block at a given height (needed because `validate` rejects an empty
    /// block); its single attribution cell is token-blind, so it never collides with token cells.
    fn carrier_at(height: u64, id: u64, secret: u8, payload: &[u8]) -> Block {
        let c = Cell {
            id,
            lock: Script {
                code_hash: [0u8; 32],
                args: b"al".to_vec(),
            },
            type_script: Script {
                code_hash: [1u8; 32],
                args: b"alice".to_vec(),
            },
            parent: None,
            timestamp: height,
            data: payload.to_vec(),
        };
        Block::assemble(
            height,
            &[(
                c,
                Committed {
                    height,
                    secret: [secret; 32],
                },
            )],
        )
    }

    // ---- Phase-1 vesting: cell finalization stamp (DESIGN-vesting-W §2.1, build-stage §3.1) ----

    #[test]
    fn finalized_at_stamps_each_cell_with_its_blocks_work_time() {
        // Each cell is stamped with the cumulative-work clock AS OF the block that finalized it.
        // Pre-PoW the clock == height, and carrier_at(h, h, ..) makes cell.id == h, so the cell
        // finalized by block h must carry finalized_at == h (== now() at that finalization).
        let mut node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        assert!(
            node.ledger.finalized_at.is_empty(),
            "genesis: nothing finalized ⇒ empty stamp map ⇒ nothing cleared (bootstrap §2.5)"
        );
        for h in 1..=3u64 {
            node.apply(&carrier_at(h, h, h as u8, format!("phase1 stamp {}", h).as_bytes()));
            assert_eq!(
                node.ledger.finalized_at.get(&h).copied(),
                Some(node.ledger.now()),
                "cell {} stamped with the work-time of the block that finalized it",
                h
            );
        }
        // A cell's finalization time is fixed once set — earlier stamps do not move as the clock runs.
        assert_eq!(node.ledger.finalized_at.get(&1).copied(), Some(1));
        assert_eq!(node.ledger.finalized_at.get(&2).copied(), Some(2));
        assert_eq!(node.ledger.finalized_at.get(&3).copied(), Some(3));
    }

    #[test]
    fn finalized_at_is_replica_deterministic() {
        // Two honest nodes finalizing the SAME blocks in the SAME order hold identical stamp maps —
        // the property Phase 2's cleared-score bridge relies on (same cleared set on every replica).
        let blocks: Vec<Block> = (1..=4u64)
            .map(|h| carrier_at(h, h, h as u8, format!("replica det {}", h).as_bytes()))
            .collect();
        let mut a = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        let mut b = Node::new(1, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        for blk in &blocks {
            a.apply(blk);
            b.apply(blk);
        }
        let mut am: Vec<(u64, u64)> = a.ledger.finalized_at.iter().map(|(k, v)| (*k, *v)).collect();
        let mut bm: Vec<(u64, u64)> = b.ledger.finalized_at.iter().map(|(k, v)| (*k, *v)).collect();
        am.sort();
        bm.sort();
        assert_eq!(am, bm, "same blocks ⇒ same finalized_at on every replica");
    }

    #[test]
    fn finalized_at_stamps_every_cell_once_and_stays_off_the_digest() {
        // Completeness + additivity: every finalized cell is stamped exactly once (map size ==
        // finalized-cell count, every id present), and the stamp is NOT in the consensus digest —
        // so it cannot perturb existing scoring/convergence (nothing reads it for finality yet).
        let mut node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        for h in 1..=5u64 {
            node.apply(&carrier_at(h, h, h as u8, format!("completeness {}", h).as_bytes()));
        }
        assert_eq!(
            node.ledger.finalized_at.len(),
            node.ledger.cells.len(),
            "exactly one stamp per finalized cell (no misses, no doubles)"
        );
        for c in &node.ledger.cells {
            assert!(node.ledger.finalized_at.contains_key(&c.id), "cell {} is stamped", c.id);
        }
        // state_digest is the 5-tuple (ids, novelty-root, pom, token-ids, work); finalized_at is
        // absent by construction, so a twin replica on the same blocks agrees on the digest
        // regardless of the (non-hashed) stamp map — additive, non-consensus-affecting.
        let mut twin = Node::new(9, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        for h in 1..=5u64 {
            twin.apply(&carrier_at(h, h, h as u8, format!("completeness {}", h).as_bytes()));
        }
        assert_eq!(
            node.ledger.state_digest(),
            twin.ledger.state_digest(),
            "digest unchanged by the stamp — it is derived state, not consensus state"
        );
    }

    // ---- Phase-2 vesting: the cleared-score bridge (DESIGN-vesting-W §2.3, build-stage §3.2) ----

    /// A carrier block at `height` (id == height ⇒ pre-PoW `finalized_at == height`) whose single
    /// attribution cell is owned by `contributor` (its `type_script.args` — the PoM key), with a
    /// distinct payload so the similarity floor never zeroes it. Lets a test give each block a
    /// different contributor and observe per-contributor clearing.
    fn carrier_for(height: u64, contributor: &[u8]) -> Block {
        let c = Cell {
            id: height,
            lock: Script {
                code_hash: [0u8; 32],
                args: b"lk".to_vec(),
            },
            type_script: Script {
                code_hash: [1u8; 32],
                args: contributor.to_vec(),
            },
            parent: None,
            timestamp: height,
            // payload = a run of a per-height-unique byte ⇒ each block's coverage is a DISJOINT
            // 4-gram set (no cross-block overlap) ⇒ every contributor earns novelty independently.
            // This isolates the VESTING cliff under test from the near-duplicate similarity floor
            // (θ=0.95), which would otherwise zero later near-identical payloads and MASK clearing
            // (a one-char-apart payload overlaps >95% and earns 0 novelty regardless of vesting).
            // 64 bytes ≫ the 4-byte shingle floor in `coverage`.
            data: vec![b'A' + (height % 26) as u8; 64],
        };
        Block::assemble(
            height,
            &[(
                c,
                Committed {
                    height,
                    secret: [height as u8; 32],
                },
            )],
        )
    }

    /// [`carrier_for`] with chosen contribution text.
    fn carrier_with(height: u64, contributor: &[u8], data: &[u8]) -> Block {
        let mut b = carrier_for(height, contributor);
        b.cells[0].data = data.to_vec();
        Block::assemble(height, &[(b.cells[0].clone(), Committed { height, secret: [height as u8; 32] })])
    }

    /// The genesis rule (Will 2026-11-17, "I just didn't want to take any money from genesis"): with
    /// `genesis_unscored`, the chain's first contribution earns no standing and no finality weight,
    /// a later copy of its text still scores zero, the next contributor scores as usual, and the
    /// genesis contributor's own later work earns standing. Off by default (byte-identical).
    #[test]
    fn genesis_unscored_takes_nothing_from_genesis() {
        let genesis_text = b"the chain's first contribution, a fix with its counterfactual test";
        let run = |rule: bool| {
            let con = Constitution { genesis_unscored: rule, ..Constitution::default() };
            let mut node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], con);
            node.apply(&carrier_with(1, b"founder", genesis_text));
            node.apply(&carrier_with(2, b"second", b"an unrelated second contribution about tide tables"));
            node.apply(&carrier_with(3, b"copier", genesis_text)); // a copy of the genesis text
            node
        };
        let node = run(true);
        let pom = |who: &[u8]| node.ledger.pom.get(who).copied().unwrap_or(0);
        let fin = node.finality_pom_weight();
        let finw = |who: &[u8]| fin.get(who).copied().unwrap_or(0);
        assert_eq!(pom(b"founder"), 0, "genesis earns no standing");
        assert_eq!(finw(b"founder"), 0, "genesis earns no finality weight");
        assert_eq!(pom(b"copier"), 0, "the genesis text still counts as said: a copy scores zero");
        assert!(pom(b"second") > 0 && finw(b"second") > 0, "the next contribution scores as usual");
        // the genesis contributor's own later work earns standing
        let mut node = node;
        node.apply(&carrier_with(4, b"founder", b"the founder's later, genuinely new work on erosion"));
        assert!(node.ledger.pom.get(&b"founder".to_vec()).copied().unwrap_or(0) > 0);
        // rule off (the default): the first cell scores like any other
        let off = run(false);
        assert!(off.ledger.pom.get(&b"founder".to_vec()).copied().unwrap_or(0) > 0);
        assert_eq!(off.ledger.pom.get(&b"second".to_vec()), node.ledger.pom.get(&b"second".to_vec()));
    }

    /// inc-M3-2 gate (DESIGN-M3 §5): `pow_enforced` with an INFINITE work_clock_ceiling must FAIL to
    /// activate at genesis admission — an infinite ceiling lets one hard block collapse the vesting
    /// window. ANTI-THEATER: drop the assert in `Node::new` ⇒ construction succeeds, no panic ⇒ RED.
    #[test]
    #[should_panic(expected = "pow_enforced requires a FINITE work_clock_ceiling")]
    fn pow_enforced_with_infinite_ceiling_is_rejected_at_genesis() {
        let con = Constitution { pow_enforced: true, work_clock_ceiling: u64::MAX, ..Constitution::default() };
        let _ = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], con);
    }

    /// inc-M3-2 gate: `vesting_w > 0` with an infinite ceiling is likewise rejected — a live vesting
    /// cliff a single hard block could mature every pending cell past at once. ANTI-THEATER as above.
    #[test]
    #[should_panic(expected = "vesting_w > 0 requires a FINITE work_clock_ceiling")]
    fn vesting_with_infinite_ceiling_is_rejected_at_genesis() {
        let con = Constitution { vesting_w: 1, work_clock_ceiling: u64::MAX, ..Constitution::default() };
        let _ = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], con);
    }

    #[test]
    fn finality_pom_weight_clears_on_the_cliff_pending_contributes_zero() {
        // §2.2/D2 cliff: a cell contributes finality PoM weight iff finalized_at ≤ now − W. Distinct
        // contributor per block ⇒ per-contributor clearing is directly observable, and the exact
        // cliff boundary (block 3 cleared, block 4 pending) is pinned.
        let w = 2u64;
        // work_clock_ceiling: finite (inc-M3-2 precondition of vesting_w>0) but non-clamping here.
        let con = Constitution { vesting_w: w, work_clock_ceiling: u64::MAX - 1, ..Constitution::default() };
        let mut node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], con);
        let who = |h: u64| format!("contrib{}", h).into_bytes();
        for h in 1..=5u64 {
            node.apply(&carrier_for(h, &who(h)));
        }
        assert_eq!(node.ledger.now(), 5, "pre-PoW clock == height after 5 blocks");
        // now == 5, frontier = now − W = 3 ⇒ blocks 1..=3 CLEARED, 4..=5 PENDING.
        let cleared = node.finality_pom_weight();
        for h in 1..=3u64 {
            assert!(
                cleared.get(&who(h)).copied().unwrap_or(0) > 0,
                "block {} finalized_at {} ≤ frontier 3 ⇒ CLEARED ⇒ contributes finality weight",
                h,
                h
            );
        }
        for h in 4..=5u64 {
            assert_eq!(
                cleared.get(&who(h)).copied().unwrap_or(0),
                0,
                "block {} finalized_at {} > frontier 3 ⇒ PENDING ⇒ ZERO finality weight",
                h,
                h
            );
        }
        // the PENDING work still earns full standing/reward via the (uncleared) attribution map —
        // vesting gates FINALITY weight only, not reward (§2.2). This is the usable-vs-gameable split.
        for h in 4..=5u64 {
            assert!(
                node.ledger.pom.get(&who(h)).copied().unwrap_or(0) > 0,
                "pending block {} still earns standing — only its FINALITY weight is withheld",
                h
            );
        }
        // ANTI-THEATER: if the bridge did NOT filter (returned the full map), blocks 4/5 would be
        // non-zero and the PENDING asserts above would fail ⇒ the filter is load-bearing, not decor.
    }

    // ---- Phase-3 dispute-during-`W`: refuted-while-pending cells never age into finality ----

    #[test]
    fn refuted_pending_cell_never_ages_into_finality_weight() {
        // Phase 3 (dispute-during-`W`): a cell gamed in and REFUTED while still pending must never
        // contribute finality PoM weight, even after it ages past `W`. Its un-refuted sibling (an
        // UPHELD challenge, which records nothing) still clears — no over-exclusion.
        let w = 2u64;
        // work_clock_ceiling: finite (inc-M3-2 precondition of vesting_w>0) but non-clamping here.
        let con = Constitution { vesting_w: w, work_clock_ceiling: u64::MAX - 1, ..Constitution::default() };
        let mut node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], con);
        let who = |h: u64| format!("contrib{}", h).into_bytes();
        // blocks 1 & 2 finalize (cell id == height). At now == 2, frontier = 2 − 2 = 0 ⇒ both PENDING.
        node.apply(&carrier_for(1, &who(1)));
        node.apply(&carrier_for(2, &who(2)));
        assert_eq!(node.ledger.now(), 2, "pre-PoW clock == height");
        // A dispute LANDS on cell 1 while it is still pending: the refuting settlement cancels its
        // unvested value (canceled > 0) ⇒ record_refutation stamps cell 1 into `refuted`.
        let refuting = crate::dispute::Settlement { canceled: 5.0, ..Default::default() };
        node.record_refutation(1, &refuting);
        // A challenge on cell 2 is UPHELD / acquitted: a zero/empty settlement records NOTHING.
        node.record_refutation(2, &crate::dispute::Settlement::default());
        assert!(node.ledger.refuted.contains(&1), "refuting settlement recorded cell 1");
        assert!(!node.ledger.refuted.contains(&2), "upheld settlement recorded nothing for cell 2");
        // advance the clock so BOTH cells age past `W` (finalized_at 1,2 would otherwise clear).
        node.apply(&carrier_for(3, &who(3)));
        node.apply(&carrier_for(4, &who(4)));
        assert_eq!(node.ledger.now(), 4);
        // now == 4, frontier = 4 − 2 = 2 ⇒ cells 1 and 2 both CLEARED the vesting cliff.
        let weight = node.finality_pom_weight();
        // (i) the REFUTED cell 1 contributes ZERO despite clearing the cliff — the dispute gate holds.
        assert_eq!(
            weight.get(&who(1)).copied().unwrap_or(0),
            0,
            "cell 1 cleared the cliff but was refuted while pending ⇒ filtered out of finality weight"
        );
        // (ii) the un-refuted sibling cell 2 clears normally — the gate does not over-exclude.
        assert!(
            weight.get(&who(2)).copied().unwrap_or(0) > 0,
            "un-refuted cell 2 aged past W ⇒ contributes finality weight"
        );
        // reward is untouched: refutation gates FINALITY weight only; the (uncleared) attribution map
        // still credits the contributor. The value-layer standing slash is the dispute mod's separate
        // rail (`apply_slashes` / soulbound::Op::Slash) — the two rails, now BOTH responsive to a
        // refutation (this build closed the finality rail; before, a slash did nothing here).
        assert!(node.ledger.pom.get(&who(1)).copied().unwrap_or(0) > 0);
        // ANTI-THEATER: drop `&& !self.ledger.refuted.contains(&c.id)` from finality_pom_weight and
        // (i) flips to non-zero ⇒ the dispute gate is load-bearing, not decoration.
    }

    #[test]
    fn refutation_is_forward_only_and_off_the_state_digest() {
        // (iii) forward-only: recording a refutation changes only FUTURE finality weight. It never
        // mutates a finalized cell, the height, or the digest of already-finalized blocks — no past
        // block un-finalizes. This also pins the design decision that `refuted` is OFF the digest.
        let w = 1u64;
        // work_clock_ceiling: finite (inc-M3-2 precondition of vesting_w>0) but non-clamping here.
        let con = Constitution { vesting_w: w, work_clock_ceiling: u64::MAX - 1, ..Constitution::default() };
        let mut node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], con);
        let who = |h: u64| format!("contrib{}", h).into_bytes();
        node.apply(&carrier_for(1, &who(1)));
        node.apply(&carrier_for(2, &who(2)));
        let height_before = node.ledger.height;
        let cells_before = node.ledger.cells.len();
        let digest_before = node.ledger.state_digest();
        node.record_refutation(1, &crate::dispute::Settlement { canceled: 3.0, ..Default::default() });
        assert_eq!(node.ledger.height, height_before, "refutation does not roll back height");
        assert_eq!(node.ledger.cells.len(), cells_before, "refutation removes no finalized cell");
        assert_eq!(
            node.ledger.state_digest(),
            digest_before,
            "`refuted` is off the digest ⇒ past finalized state is byte-identical (forward-only)"
        );
    }

    #[test]
    fn genesis_clears_nothing_so_bonded_pos_carries_finality() {
        // §2.5 bootstrap: at genesis nothing has aged past W ⇒ the finality PoM map is empty ⇒ every
        // Validator.pom sourced from it is 0 ⇒ bonded PoS carries finality from block zero, with NO
        // special-case code — it falls out of the definition.
        let con = Constitution { vesting_w: 4, work_clock_ceiling: u64::MAX - 1, ..Constitution::default() };
        let node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], con);
        let cleared = node.finality_pom_weight();
        assert!(cleared.is_empty(), "genesis: no finalized cells ⇒ nothing cleared ⇒ empty PoM map");
        // Assemble the validator set the production way: each Validator.pom sourced from the cleared
        // map (0 here). A full PoS quorum still finalizes; the PoM dimension is simply absent.
        let pom_of = |who: &[u8]| cleared.get(who).copied().unwrap_or(0) as f64;
        let all = vec![
            Validator { pom: pom_of(b"a"), ..v(0, 0.0, 100.0, 0.0) },
            Validator { pom: pom_of(b"b"), ..v(1, 0.0, 100.0, 0.0) },
        ];
        assert!(
            node.checkpoint_finalizes(&all, &all),
            "genesis ⇒ PoS-only finality: bonded stake finalizes with zero cleared PoM weight"
        );
    }

    #[test]
    fn vesting_w_zero_is_inert_bridge_equals_full_attribution() {
        // Additive default (§4 D-note): W == 0 ⇒ every finalized cell is already cleared ⇒ the
        // finality bridge is byte-identical to the full attribution map. The feature is inert until
        // governance sets W, mirroring quorum_floor_bps/horizon defaulting to 0.
        let mut node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        assert_eq!(node.constitution.vesting_w, 0, "default W is inert (0)");
        for h in 1..=5u64 {
            node.apply(&carrier_for(h, format!("c{}", h).as_bytes()));
        }
        let bridge: std::collections::BTreeMap<Vec<u8>, u64> =
            node.finality_pom_weight().into_iter().collect();
        let full: std::collections::BTreeMap<Vec<u8>, u64> =
            node.ledger.pom.iter().map(|(k, v)| (k.clone(), *v)).collect();
        assert!(!bridge.is_empty(), "sanity: five distinct contributors earned standing");
        assert_eq!(bridge, full, "W=0 ⇒ cleared score == full attribution (inert bridge)");
    }

    #[test]
    fn standing_and_finality_are_structural_novelty_only_no_value_layer_leak() {
        // FENCE (ADR §8 / §8.1 + docs/DESIGN-novelty-split-structural-vs-value.md): the finality
        // franchise must be a PURE function of STRUCTURAL novelty (coverage + the Q16.16 similarity
        // floor) over the finalized cells, with NOTHING from the value layer (the value_v5..v8
        // learned/outcome factor, or any CRPC judgment) reaching it. This is the decorrelation the
        // binding-sufficiency "correlated failure domain" argument requires: finality's projection
        // must not be the same gamed quantity reward pays on, so a wash deviation that games reward
        // cannot, by that fact alone, also game the franchise.
        //
        // We pin it as a reproducibility identity: standing and the finality bridge are reproducible
        // from the structural oracle ALONE. If anyone later wires a value_v*-gated term into standing,
        // this identity breaks and the test fails -- the concrete, checkable form of "never wired in".
        // HONEST SCOPE: this fences the value layer OUT of finality (decorrelation). It does NOT make
        // the gated structural quantity un-gameable -- coverage-novelty is gain-covering only inside
        // the canonicalization frontier (near-duplicates, via the similarity floor); wash across
        // semantically-equivalent re-encodings stays open and is contained by vesting + dispute +
        // anti-concentration, not by this fence.
        let mut node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        for h in 1..=6u64 {
            node.apply(&carrier_for(h, format!("c{}", h).as_bytes()));
        }
        // (1) live standing == the structural-novelty-only oracle over the finalized cells.
        let structural = crate::pom_scores_with_similarity_floor_q16(
            &node.ledger.cells, node.constitution.theta_sim_q16);
        assert_eq!(
            node.ledger.pom, structural,
            "standing must equal the structural-novelty oracle -- no value-layer term may leak in"
        );
        // (2) the finality bridge is the SAME structural quantity, filtered to cleared+unrefuted cells
        //     (W=0 here ⇒ all clear). Finality reads structural novelty, never a learned/CRPC value.
        let bridge: std::collections::BTreeMap<Vec<u8>, u64> =
            node.finality_pom_weight().into_iter().collect();
        let structural_bt: std::collections::BTreeMap<Vec<u8>, u64> = structural.into_iter().collect();
        assert_eq!(
            bridge, structural_bt,
            "finality_pom_weight must be the structural oracle over cleared cells -- value layer fenced out"
        );
    }

    #[test]
    fn multi_hop_token_flow_across_blocks() {
        // A→B→C: a value cell owned by alice moves to bob, then bob's RECEIVED cell moves to carol
        // in a later block. The second hop is only possible because `apply` persisted bob's output.
        let node = &mut Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        node.ledger.token_cells.push(ft_cell(b"USD", b"alice", 10)); // alice holds 10 USD
        let xfer = |from: &'static [u8], to: &'static [u8]| TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", from, 10)],
            outputs: vec![ft_cell(b"USD", to, 10)],
        };

        // hop 1: alice → bob.
        let b1 = carrier_at(1, 1, 11, b"first hop attribution payload")
            .with_token_txs(vec![xfer(b"alice", b"bob")]);
        assert!(node.validate(&b1), "alice's live cell must spend");
        node.apply(&b1);
        let owners: Vec<Vec<u8>> = node
            .ledger
            .token_cells
            .iter()
            .map(|c| c.lock.args.clone())
            .collect();
        assert_eq!(
            owners,
            vec![b"bob".to_vec()],
            "after hop 1 only bob holds the value (alice retired, bob persisted)"
        );

        // hop 2: bob → carol — spends the cell bob RECEIVED in block 1 (impossible before persistence).
        let b2 = carrier_at(2, 2, 22, b"second hop attribution payload")
            .with_token_txs(vec![xfer(b"bob", b"carol")]);
        assert!(
            node.validate(&b2),
            "bob must be able to spend the output it received in an earlier block"
        );
        node.apply(&b2);
        let owners: Vec<Vec<u8>> = node
            .ledger
            .token_cells
            .iter()
            .map(|c| c.lock.args.clone())
            .collect();
        assert_eq!(
            owners,
            vec![b"carol".to_vec()],
            "after hop 2 only carol holds the value — full A→B→C flow"
        );
    }

    #[test]
    fn output_is_unspendable_until_its_producing_block_is_applied() {
        // The exact bug the persistence change fixes: bob's output cannot be spent until the block
        // that produces it is applied. Rejected pre-apply (it isn't in `token_cells`), accepted after.
        let node = &mut Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        node.ledger.token_cells.push(ft_cell(b"USD", b"alice", 10));
        let alice_to_bob = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"alice", 10)],
            outputs: vec![ft_cell(b"USD", b"bob", 10)],
        };
        let bob_to_carol = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"bob", 10)],
            outputs: vec![ft_cell(b"USD", b"carol", 10)],
        };
        // bob's cell does not exist yet ⇒ spending it is rejected by the existence gate.
        let premature =
            carrier_at(1, 1, 11, b"premature spend payload").with_token_txs(vec![bob_to_carol.clone()]);
        assert!(
            !node.validate(&premature),
            "spent an output that was never persisted"
        );
        // apply the block that PRODUCES bob's cell ...
        let produce = carrier_at(1, 1, 11, b"produce bob payload").with_token_txs(vec![alice_to_bob]);
        assert!(node.validate(&produce));
        node.apply(&produce);
        // ... and now the identical bob→carol spend validates at the next height.
        let now_ok = carrier_at(2, 2, 22, b"now spendable payload").with_token_txs(vec![bob_to_carol]);
        assert!(
            node.validate(&now_ok),
            "persisted output still unspendable — persistence did not take"
        );
    }

    #[test]
    fn token_movement_leaves_attribution_unchanged() {
        // Token state is SEPARATE: moving value must not perturb the attribution fold (`cells`,
        // novelty index, `pom`). Same carrier cell with vs without a token tx ⇒ identical attribution
        // digest, different token digest. This is the whole reason `token_cells` is its own set.
        let carrier = carrier_at(1, 1, 11, b"identical attribution payload across both runs");

        // run A: carrier only, no token movement.
        let mut a = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        a.apply(&carrier);

        // run B: same carrier, but the block also carries a conserving transfer.
        let mut b = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        b.ledger.token_cells.push(ft_cell(b"USD", b"alice", 10));
        let xfer = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"alice", 10)],
            outputs: vec![ft_cell(b"USD", b"bob", 10)],
        };
        b.apply(&carrier.clone().with_token_txs(vec![xfer]));

        let (a_ids, a_root, a_pom, a_tok, a_work) = a.ledger.state_digest();
        let (b_ids, b_root, b_pom, b_tok, b_work) = b.ledger.state_digest();
        assert_eq!(
            (&a_ids, &a_root, &a_pom, a_work),
            (&b_ids, &b_root, &b_pom, b_work),
            "token movement perturbed the attribution fold or the work clock"
        );
        assert_ne!(
            a_tok, b_tok,
            "token movement must show up in the token digest (it changed token state)"
        );
        assert!(a_tok.is_empty(), "the no-token run must hold no token cells");
    }

    // ---- soulbound identities (TokenStandard::Soulbound, tokens::soulbound) ----

    const SB_COL: &[u8] = b"test-identity-v1";

    fn sb_cell(id: u64, lock: &[u8], data: Vec<u8>) -> Cell {
        Cell {
            id,
            lock: Script { code_hash: [0u8; 32], args: lock.to_vec() },
            type_script: Script { code_hash: crate::tokens::soulbound::CODE_HASH, args: SB_COL.to_vec() },
            parent: None,
            timestamp: 0,
            data,
        }
    }
    fn sb_auth(id: u64, lock: &[u8], generation: u64) -> Cell {
        sb_cell(id, lock, crate::tokens::soulbound::encode_authority(generation))
    }
    fn sb_ident(id: u64, lock: &[u8], serial: u64, holder: u8) -> Cell {
        use crate::tokens::soulbound::{encode_identity, Identity, Tier};
        sb_cell(id, lock, encode_identity(&Identity { serial, tier: Tier::Identity, holder: [holder; 32] }))
    }
    fn sb_tx(inputs: Vec<Cell>, outputs: Vec<Cell>) -> TokenTx {
        TokenTx {
            standard: TokenStandard::Soulbound,
            code_hash: crate::tokens::soulbound::CODE_HASH,
            args: SB_COL.to_vec(),
            inputs,
            outputs,
            auths: vec![],
        }
    }

    #[test]
    fn soulbound_cells_move_only_under_their_own_rule() {
        let (mut node, block) = node_and_carrier_block();
        node.ledger.token_cells.push(sb_auth(1, b"k0", 0));
        node.ledger.token_cells.push(ft_cell(b"USD", b"alice", 10));
        // the honest mint validates
        let mint = sb_tx(vec![sb_auth(1, b"k0", 0)], vec![sb_auth(2, b"k1", 1), sb_ident(3, b"c", 1, 9)]);
        assert!(node.validate(&block.clone().with_token_txs(vec![mint.clone()])));
        // a USD transfer that smuggles a soulbound output (a mint with no authority, unchecked by the
        // fungible rule) is rejected by the cell's real code hash
        let smuggle = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"alice", 10)],
            outputs: vec![ft_cell(b"USD", b"bob", 10), sb_ident(4, b"m", 2, 9)],
        };
        assert!(!smuggle.is_valid(), "a soulbound cell rode a fungible tx");
        // a fungible tx declared over the soulbound code hash cannot treat identities as amounts
        let mut disguised = smuggle.clone();
        disguised.code_hash = crate::tokens::soulbound::CODE_HASH;
        disguised.args = SB_COL.to_vec();
        disguised.inputs = vec![sb_auth(1, b"k0", 0)];
        disguised.outputs = vec![sb_auth(2, b"k1", 1)];
        assert!(!disguised.is_valid(), "the soulbound code hash under another standard");
        // a soulbound tx cannot carry another token's cells (no smuggling vehicle either way)
        let mut vehicle = mint.clone();
        vehicle.outputs.push(ft_cell(b"USD", b"mallory", 1_000_000));
        assert!(!vehicle.is_valid(), "a USD mint rode a soulbound tx");
        // a soulbound tx must name the soulbound program
        let mut wrong_code = mint.clone();
        wrong_code.code_hash = [21u8; 32];
        assert!(!wrong_code.is_valid());
        // nor another collection's cells
        let mut other_col = mint;
        other_col.outputs[1].type_script.args = b"other-collection".to_vec();
        assert!(!other_col.is_valid());
    }

    /// Token confinement for every standard (found 2026-11-17 while building soulbound identities):
    /// `is_valid` conserves only the DECLARED token and `apply_transition` persists every output, so a
    /// third token's cells could ride a declared transfer unchecked and be minted from nothing. JUL was
    /// already safe (its own rule keys on the real cells) and soulbound cells are confined above; the
    /// same now holds for any token. JUL cells may still ride, under the JUL rule.
    #[test]
    fn a_token_tx_cannot_mint_another_token_from_nothing() {
        let (mut node, block) = node_and_carrier_block();
        node.ledger.token_cells.push(ft_cell(b"USD", b"alice", 10));
        let honest = TokenTx {
            standard: TokenStandard::Fungible,
            auths: vec![],
            code_hash: [20u8; 32],
            args: b"USD".to_vec(),
            inputs: vec![ft_cell(b"USD", b"alice", 10)],
            outputs: vec![ft_cell(b"USD", b"bob", 10)],
        };
        assert!(honest.is_valid());
        assert!(node.validate(&block.clone().with_token_txs(vec![honest.clone()])));
        // the USD transfer carries an EUR output nobody issued: EUR from nothing
        let mut smuggle = honest.clone();
        smuggle.outputs.push(ft_cell(b"EUR", b"mallory", 1_000_000));
        assert!(!smuggle.is_valid(), "an EUR mint rode a USD transfer");
        assert!(!node.validate(&block.clone().with_token_txs(vec![smuggle])));
        // the same token program under another issuer is another token
        let mut same_code = honest.clone();
        same_code.outputs.push(ft_cell(b"USD-fake", b"mallory", 5));
        assert!(!same_code.is_valid(), "another issuer's cell rode the tx");
        // an NFT tx cannot carry fungible cells either
        let mut nft_vehicle = honest.clone();
        nft_vehicle.standard = TokenStandard::Nft;
        nft_vehicle.args = b"ART".to_vec();
        nft_vehicle.inputs = vec![];
        nft_vehicle.outputs = vec![ft_cell(b"USD", b"mallory", 7)];
        assert!(!nft_vehicle.is_valid(), "a USD mint rode an NFT tx");
    }

    #[test]
    fn identity_mints_carry_zero_pom_and_zero_finality_weight() {
        // B2, the load-bearing property of the soulbound lane: identities carry ZERO PoM standing and
        // ZERO finality weight. Two replicas apply the same N contribution blocks; replica B also mints
        // an identity in every block and re-tiers one. The holders are the SAME 32 bytes as the
        // contributor key, so any fold of identity cells into attribution would show up as a changed
        // score. Vesting W > 0, so `finality_pom_weight` (cleared cells only) is a different map from
        // `pom` and both are checked. After every block: identical cells, index root, PoM, work clock
        // and finality weight; only token state differs.
        use crate::tokens::soulbound::{encode_identity, Identity, Tier};
        const N: u64 = 6;
        let contributor = [0xAAu8; 32];
        let c = Constitution { vesting_w: 2, work_clock_ceiling: 1 << 20, ..Default::default() };
        let carrier = |h: u64| {
            let cell = Cell {
                id: h,
                lock: Script { code_hash: [0u8; 32], args: b"al".to_vec() },
                type_script: Script { code_hash: [1u8; 32], args: contributor.to_vec() },
                parent: None,
                timestamp: h,
                data: format!("contribution {h}: a distinct note about tides, light and rivers").into_bytes(),
            };
            Block::assemble(h, &[(cell, Committed { height: h, secret: [h as u8; 32] })])
        };
        let ident = |id: u64, serial: u64, tier: Tier| {
            sb_cell(id, b"issuer-cell", encode_identity(&Identity { serial, tier, holder: contributor }))
        };
        let mut a = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], c.clone());
        let mut b = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], c);
        b.ledger.token_cells.push(sb_auth(1000, b"k0", 0));
        for h in 1..=N {
            let g = h - 1;
            let mut inputs = vec![sb_auth(1000 + g, b"k", g)];
            let mut outputs = vec![sb_auth(1000 + h, b"k", h), ident(2000 + h, h, Tier::Identity)];
            if h == 4 {
                // re-tier serial 1 to member in the same tx
                inputs.push(ident(2001, 1, Tier::Identity));
                outputs.push(ident(3001, 1, Tier::Member));
            }
            if g == 0 {
                inputs[0] = sb_auth(1000, b"k0", 0);
            }
            let block_b = carrier(h).with_token_txs(vec![sb_tx(inputs, outputs)]);
            assert!(b.validate(&block_b), "mint block {h} must be a VALID block, not just applied");
            a.apply(&carrier(h));
            b.apply(&block_b);

            let (a_ids, a_root, a_pom, a_tok, a_work) = a.ledger.state_digest();
            let (b_ids, b_root, b_pom, b_tok, b_work) = b.ledger.state_digest();
            assert_eq!(
                (&a_ids, &a_root, &a_pom, a_work),
                (&b_ids, &b_root, &b_pom, b_work),
                "block {h}: an identity mint moved cells, the index root, PoM or the work clock"
            );
            assert_eq!(
                a.finality_pom_weight(),
                b.finality_pom_weight(),
                "block {h}: an identity mint moved finality weight"
            );
            assert_ne!(a_tok, b_tok, "the mints are real token state");
            assert!(!b.ledger.pom.contains_key(SB_COL), "the collection id never becomes a PoM key");
            // the finality decision itself, fed from the bridge, is the same on both replicas
            let sourced = |n: &Node| {
                let w = n.finality_pom_weight().get(contributor.as_slice()).copied().unwrap_or(0);
                vec![v(0, 0.0, 100.0, w as f64), v(1, 0.0, 100.0, 0.0)]
            };
            let (va, vb) = (sourced(&a), sourced(&b));
            assert_eq!(
                a.checkpoint_finalizes(&va[..1], &va),
                b.checkpoint_finalizes(&vb[..1], &vb),
                "block {h}: the finality decision changed"
            );
        }
        let identities = b
            .ledger
            .token_cells
            .iter()
            .filter(|c| matches!(crate::tokens::soulbound::decode(&c.data), Some(crate::tokens::soulbound::Record::Identity(_))))
            .count();
        assert_eq!(identities as u64, N, "N identities live (serial 1 re-tiered, not duplicated)");
        assert!(a.finality_pom_weight().contains_key(contributor.as_slice()), "vesting cleared some weight (non-vacuous)");
        assert_ne!(a.finality_pom_weight(), a.ledger.pom.clone(), "W > 0 makes the two maps differ (both checked)");
    }

    #[test]
    fn one_mint_limit_of_the_lock_args_rule_is_real() {
        // The vibeswap-sbt design flagged this from reading the code; this test settles it. Fungible
        // and Nft derive mint authority from an input whose lock.args EQUALS the token args. A lock
        // that can sign at all is a 32-byte one-time Lamport root (`verify_sig`), so the token args
        // must BE that root, and the authority cell must come back under the same lock to keep minting.
        use noesis_core::lamport;
        let seed = [0x51u8; 32];
        let root = lamport::keygen_root(&seed);
        let issuer = root.to_vec();
        let code = [21u8; 32]; // the Nft analog
        let nft = |owner: &[u8], token: &[u8]| Cell {
            id: 1,
            lock: Script { code_hash: [0u8; 32], args: owner.to_vec() },
            type_script: Script { code_hash: code, args: issuer.clone() },
            parent: None,
            timestamp: 0,
            data: token.to_vec(),
        };
        let authority = nft(&issuer, b"authority");
        let live = vec![authority.clone()];
        let mint = |successor: Cell, piece: &[u8]| TokenTx {
            standard: TokenStandard::Nft,
            code_hash: code,
            args: issuer.clone(),
            inputs: vec![authority.clone()],
            outputs: vec![successor, nft(b"alice", piece)],
            auths: vec![],
        };

        // Mint 1, signed by the authority key: valid.
        let mut m1 = mint(authority.clone(), b"piece-1");
        let d1 = m1.digest();
        m1.auths = vec![lamport::sign(&seed, &d1)];
        assert!(m1.is_valid_in_ledger(&live, true), "first mint, signed by the one-time key");

        // Way out 1, rotate the authority to a fresh key: the successor's lock.args no longer equals
        // the token args, so the next mint has no authority at all.
        let fresh = lamport::keygen_root(&[0x52u8; 32]);
        let rotated = nft(&fresh, b"authority");
        let after_rotation = TokenTx { inputs: vec![rotated.clone()], ..mint(rotated, b"piece-2") };
        assert!(!after_rotation.is_valid(), "a rotated authority cannot mint: rotation loses the authority");

        // Way out 2, keep the lock: the second mint needs a second signature from the SAME one-time
        // key over a different digest. The code accepts it (verify tracks no usage) ...
        let mut m2 = mint(authority.clone(), b"piece-2");
        let d2 = m2.digest();
        assert_ne!(d1, d2);
        m2.auths = vec![lamport::sign(&seed, &d2)];
        assert!(m2.is_valid_in_ledger(&live, true), "the reused key is accepted");
        // ... and two signatures under one Lamport key let a third party sign a digest the key never
        // signed: per bit, take the 64-byte chunk (preimage + sibling hash) from whichever signature
        // signed that bit value.
        let bit = |d: &[u8; 32], i: usize| (d[i / 8] >> (i % 8)) & 1;
        let mut d3 = d1;
        let mut flipped = 0;
        for i in 0..256 {
            if bit(&d1, i) != bit(&d2, i) && i % 2 == 0 {
                d3[i / 8] ^= 1 << (i % 8); // take d2's bit at the even differing positions
                flipped += 1;
            }
        }
        assert!(flipped > 0 && d3 != d2, "d3 is a third digest");
        let (s1, s2) = (&m1.auths[0], &m2.auths[0]);
        let forged: Vec<u8> = (0..256)
            .flat_map(|i| {
                let src = if bit(&d3, i) == bit(&d1, i) { s1 } else { s2 };
                src[i * 64..i * 64 + 64].to_vec()
            })
            .collect();
        assert!(lamport::verify(&root, &d3, &forged), "a forged signature over a digest the issuer never signed");
        // Honest scope: a forger must still find a tx whose digest agrees with d1 and d2 wherever they
        // agree (about half the 256 bits after two signatures). Each further reuse shrinks that set,
        // so the key's security falls with every mint. Either way the rule forces the reuse.
        let agree = (0..256).filter(|&i| bit(&d1, i) == bit(&d2, i)).count();
        assert!(agree < 256 && agree > 0);

        // And a collection id that is not a 32-byte root (a readable name) can never sign: once
        // control binding is on, its authority cell cannot be spent even once.
        let named = Cell { lock: Script { code_hash: [0u8; 32], args: b"vibeswap-identity-v1".to_vec() }, ..authority };
        assert!(!TokenTx::verify_sig(&named.lock.args, &d1, &m1.auths[0]), "a 20-byte lock.args cannot authorize");
    }

    #[test]
    fn soulbound_key_chain_mints_two_and_three_times_without_reusing_a_key() {
        // The fix, in the soulbound standard: authority is the collection's linear authority cell,
        // and its lock is free, so each spend re-creates it under the NEXT one-time key. Three
        // consecutive mints, each signed for real by a key that signs exactly one digest.
        use noesis_core::lamport;
        let keys: Vec<[u8; 32]> = (0..4u8).map(|g| [0x60 + g; 32]).collect();
        let roots: Vec<[u8; 32]> = keys.iter().map(lamport::keygen_root).collect();
        let mut node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        node.ledger.token_cells.push(sb_auth(100, &roots[0], 0));
        let mut signed: Vec<[u8; 32]> = Vec::new();
        for g in 0..3usize {
            let h = g as u64 + 1;
            let mut tx = sb_tx(
                vec![sb_auth(100 + g as u64, &roots[g], g as u64)],
                vec![sb_auth(101 + g as u64, &roots[g + 1], h), sb_ident(200 + h, b"cell-key", h, 9)],
            );
            let d = tx.digest();
            // an unsigned or wrong-key spend of this generation's authority is refused when presented
            if g > 0 {
                tx.auths = vec![lamport::sign(&keys[g - 1], &d)];
                assert!(!tx.is_valid_in_ledger(&node.ledger.token_cells, true), "the previous key cannot spend generation {g}");
            }
            tx.auths = vec![lamport::sign(&keys[g], &d)];
            assert!(tx.is_valid_in_ledger(&node.ledger.token_cells, true), "mint {h} signed by key {g}");
            let block = carrier_at(h, h, h as u8, format!("carrier payload for mint number {h}").as_bytes())
                .with_token_txs(vec![tx]);
            assert!(node.validate(&block), "mint block {h}");
            node.apply(&block);
            signed.push(d);
        }
        let distinct: std::collections::HashSet<[u8; 32]> = roots.iter().copied().collect();
        assert_eq!(distinct.len(), 4, "four generations, four distinct one-time keys");
        assert_eq!(signed.len(), 3, "keys 0, 1 and 2 each signed exactly one digest; key 3 none yet");
        let live_auth: Vec<&Cell> = node
            .ledger
            .token_cells
            .iter()
            .filter(|c| c.data == crate::tokens::soulbound::encode_authority(3))
            .collect();
        assert_eq!(live_auth.len(), 1, "one authority, at generation 3");
        assert_eq!(live_auth[0].lock.args, roots[3].to_vec(), "locked by the unused fourth key");
        let identities = node.ledger.token_cells.iter().filter(|c| c.data.first() == Some(&1)).count();
        assert_eq!(identities, 3, "three mints landed");
    }

    #[test]
    fn soulbound_mint_of_a_live_serial_is_rejected_in_ledger() {
        let (mut node, block) = node_and_carrier_block();
        node.ledger.token_cells.push(sb_auth(1, b"k0", 0));
        node.ledger.token_cells.push(sb_ident(5, b"c", 7, 9)); // serial 7 is live
        let dup = sb_tx(vec![sb_auth(1, b"k0", 0)], vec![sb_auth(2, b"k1", 1), sb_ident(6, b"c2", 7, 8)]);
        assert!(dup.is_valid(), "the pure rule cannot see the ledger");
        assert!(!dup.is_valid_in_ledger(&node.ledger.token_cells, false), "serial 7 minted twice");
        assert!(!node.validate(&block.clone().with_token_txs(vec![dup])));
        let fresh = sb_tx(vec![sb_auth(1, b"k0", 0)], vec![sb_auth(2, b"k1", 1), sb_ident(6, b"c2", 8, 8)]);
        assert!(node.validate(&block.with_token_txs(vec![fresh])));
    }

    #[test]
    fn pos_pom_both_dims_finalize() {
        // two validators each carrying capital (pos) AND contribution (pom); both vote.
        let all = vec![v(0, 0.0, 100.0, 100.0), v(1, 0.0, 100.0, 100.0)];
        assert!(finalizes_pos_pom(&all, &all, 1, 0, false, TWO_THIRDS_BPS, 0));
    }

    // ---- cumulative-work clock (the canonical `now`) ----

    #[test]
    fn cumulative_work_clock_is_monotone_and_degrades_to_height_pre_pow() {
        // PRE-POW, WORK_PER_BLOCK == 1, so the cumulative-work clock is EXACTLY the height-clock:
        // strictly monotone and replica-deterministic. When real PoW lands, `block_work` returns
        // mined difficulty and this same clock keeps being the single `now` with no call-site
        // change — the "right interface" the height-clock degenerate case hides behind.
        assert_eq!(
            block_work(&carrier_at(1, 1, 1, b"pre-pow degenerate"), &Constitution::default()),
            WORK_PER_BLOCK,
            "pre-PoW every block contributes exactly WORK_PER_BLOCK"
        );

        let mut node = Node::new(0, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        assert_eq!(node.ledger.now(), 0, "genesis clock is 0");
        let mut prev = 0u64;
        for h in 1..=5u64 {
            node.apply(&carrier_at(h, h, h as u8, format!("clock filler {}", h).as_bytes()));
            assert_eq!(node.ledger.now(), node.ledger.height, "clock must track height pre-PoW");
            assert_eq!(node.ledger.now(), h, "clock must equal blocks finalized pre-PoW");
            assert!(node.ledger.now() > prev, "clock must be strictly monotone");
            prev = node.ledger.now();
        }

        // replica-determinism: a second node finalizing the SAME blocks reads the SAME clock (also
        // folded into state_digest, so the 2-node / gaming convergence harnesses assert it too).
        let mut other = Node::new(1, vec![v(0, 0.0, 100.0, 100.0)], Constitution::default());
        for h in 1..=5u64 {
            other.apply(&carrier_at(h, h, h as u8, format!("clock filler {}", h).as_bytes()));
        }
        assert_eq!(
            node.ledger.now(),
            other.ledger.now(),
            "replicas diverged on the work clock"
        );
    }

    #[test]
    fn checkpoint_finalizes_sources_now_from_the_cumulative_work_clock() {
        // ANTI-THEATER for the wiring: `Node::checkpoint_finalizes` must feed the LIVE clock into
        // the finality decision, not a hardcoded `now`. We build a set whose outcome FLIPS with
        // `now` via differential franchise decay — an abstaining validator that is fresh at now=0
        // but fully decayed at now=horizon — then advance the clock by finalizing `horizon` blocks
        // and assert the checkpoint tracks the now=clock branch. Hardcoding now=0 flips it RED.
        let horizon = 4u64;
        let mut c = Constitution::default();
        c.horizon = horizon;
        c.decay_pos = true; // symmetric decay ⇒ the abstainer's weight fully fades at the horizon

        // A votes and stays fresh at now=horizon (heartbeat=horizon); the abstainer is fresh at
        // now=0 but fully decayed at now=horizon. Both carry pos+pom so anti-concentration holds.
        let mut a = v(0, 0.0, 1.0, 2.0);
        a.last_heartbeat = horizon;
        let abstainer = v(1, 0.0, 1.0, 2.0); // last_heartbeat = 0
        let all = vec![a.clone(), abstainer];
        let voters = vec![a];

        // The discriminator is real: the SAME set is rejected at now=0, finalizes at now=horizon.
        assert!(
            !super::finalizes(&c, &voters, &all, 0),
            "precondition: must NOT finalize at now=0 (else the test proves nothing)"
        );
        assert!(
            super::finalizes(&c, &voters, &all, horizon),
            "precondition: must finalize at now=horizon"
        );

        // A node whose clock has not advanced matches the now=0 branch (reject); after finalizing
        // `horizon` blocks the clock reads `horizon` and the SAME checkpoint finalizes — proving
        // `now` is sourced from the clock, not a constant.
        let mut node = Node::new(0, all.clone(), c);
        assert_eq!(node.ledger.now(), 0);
        assert!(
            !node.checkpoint_finalizes(&voters, &all),
            "clock at 0 ⇒ must match the now=0 branch (reject)"
        );
        for h in 1..=horizon {
            node.apply(&carrier_at(h, h, h as u8, format!("advance {}", h).as_bytes()));
        }
        assert_eq!(node.ledger.now(), horizon);
        assert_eq!(node.ledger.now(), node.ledger.height, "pre-PoW the clock == height");
        assert!(
            node.checkpoint_finalizes(&voters, &all),
            "clock at horizon ⇒ must match the now=horizon branch (finalize)"
        );
    }

    #[test]
    fn live_finalizes_wrapper_routes_through_pos_pom_not_the_pow_mix() {
        // T3-WIRING ANTI-THEATER: the LIVE `runtime::finalizes` (the wrapper every node call site
        // uses) must route through `finalizes_pos_pom` — PoW out of finality + anti-concentration —
        // NOT the PoW-inclusive constitution mix. The existing tests above exercise
        // `finalizes_pos_pom` DIRECTLY; this one pins the wrapper itself, so reverting `finalizes`
        // back to `finalizes_hybrid(c.mix, ...)` goes RED.
        //
        // A,B vote carrying PoW+PoM but NO PoS; C (PoS-only) abstains.
        let a = v(0, 1.0, 0.0, 1.0);
        let b = v(1, 1.0, 0.0, 1.0);
        let c_pos = v(2, 0.0, 1.0, 0.0);
        let all = vec![a.clone(), b.clone(), c_pos];
        let voters = vec![a, b];
        let c = Constitution::default(); // NCI mix 10/30/60

        // PRECONDITION — the discriminator is real: under the OLD PoW-inclusive rule, A+B's
        // PoW+PoM weight (2×(0.10+0.60)=1.40 of 1.70 ≈ 82%) clears 2/3, so it WOULD finalize.
        assert!(
            crate::consensus::finalizes_hybrid(
                &voters, &all, c.mix, 0, c.horizon, c.decay_pos, c.threshold_bps, c.quorum_floor_bps,
            ),
            "precondition: the PoW-inclusive rule WOULD finalize this set (else the test proves nothing)"
        );
        // THE WIRING: the live wrapper must REJECT it — PoW is excluded and PoS is absent from the
        // voters, so the anti-concentration floor (dim_ok pos) fails.
        assert!(
            !super::finalizes(&c, &voters, &all, 0),
            "live finalization still counts PoW / skips anti-concentration — T3 wiring not live"
        );
    }

    #[test]
    fn pom_alone_cannot_finalize_anti_concentration() {
        // a PoM "whale" (no capital) + a capital holder (no PoM). The whale alone clears 2/3 of the
        // PoS+PoM SET, but contributes ZERO to the capital axis ⇒ anti-concentration must reject it.
        let whale = v(0, 0.0, 0.0, 200.0);
        let capital = v(1, 0.0, 100.0, 0.0);
        let all = vec![whale.clone(), capital.clone()];
        let pom_only = vec![whale];
        assert!(
            !finalizes_pos_pom(&pom_only, &all, 1, 0, false, TWO_THIRDS_BPS, 0),
            "PoM unilaterally finalized — capital-orthogonality not enforced"
        );
        // but both axes participating DOES finalize.
        assert!(finalizes_pos_pom(&all, &all, 1, 0, false, TWO_THIRDS_BPS, 0));
    }

    #[test]
    fn pow_is_excluded_from_finality() {
        // a PoW giant with no stake/contribution must not help finalize — PoW is out of the gadget.
        let pow_giant = v(0, 1_000_000.0, 0.0, 0.0);
        let pos = v(1, 0.0, 100.0, 0.0);
        let pom = v(2, 0.0, 0.0, 100.0);
        let all = vec![pow_giant.clone(), pos.clone(), pom.clone()];
        // PoW giant alone: FINALITY_MIX zeroes pow ⇒ contributes nothing ⇒ cannot finalize.
        assert!(!finalizes_pos_pom(
            &[pow_giant],
            &all,
            1,
            0,
            false,
            TWO_THIRDS_BPS,
            0
        ));
        // the two fast-final dimensions together finalize, PoW irrelevant.
        assert!(finalizes_pos_pom(&[pos, pom], &all, 1, 0, false, TWO_THIRDS_BPS, 0));
        // the mix really does exclude PoW.
        assert_eq!(FINALITY_MIX.pow, 0.0);
        assert_eq!(MIN_DIM_BPS, 5000);
    }

    #[test]
    fn quorum_floor_prevents_minority_finalization_safe_halt() {
        // SAFETY (quorum floor wired into the live finality gate, 2026-07-11). Two identically
        // registered validators A,B, each holding exactly 50% of BOTH dimensions (so either passes
        // anti-concentration). A stays live; B decays fully out (stale heartbeat at now=horizon,
        // symmetric decay). The vector: with Q=0 the denominator collapses to the live weight, so
        // A finalizes ALONE — a minority of the registered base finalizes a checkpoint the absent
        // half never saw. A nonzero floor anchors the denominator to the FULL registered base, so
        // A's 50% cannot clear the bar ⇒ SAFE HALT until participation returns. This is the
        // block-logistics §123 backstop; it is INERT whenever the gate hardcodes 0.
        let horizon = 100u64;
        let now = horizon;
        let mut a = v(0, 0.0, 100.0, 100.0);
        a.last_heartbeat = horizon; // fresh ⇒ retention 1.0
        let b = v(1, 0.0, 100.0, 100.0); // last_heartbeat 0 ⇒ fully decayed at now=horizon
        let all = vec![a.clone(), b];
        let voters = vec![a.clone()];

        // Q = 0 (today's default): the sole live validator finalizes a minority checkpoint — the
        // exact behavior we are making it possible to close.
        assert!(
            finalizes_pos_pom(&voters, &all, now, horizon, true, TWO_THIRDS_BPS, 0),
            "precondition: with no floor, the live minority finalizes (else the test proves nothing)"
        );

        // A high floor keeps the denominator anchored to the full registered base ⇒ 50% < bar ⇒
        // the checkpoint does NOT finalize (safe halt). This goes RED if the gate ignores the floor.
        assert!(
            !finalizes_pos_pom(&voters, &all, now, horizon, true, TWO_THIRDS_BPS, 9000),
            "quorum floor not enforced on the finality gate — minority finalization still possible"
        );

        // The floor is not a blanket halt: with FULL participation (both fresh and voting) the same
        // floor finalizes — it gates minority finalization, not honest liveness.
        let mut b_live = v(1, 0.0, 100.0, 100.0);
        b_live.last_heartbeat = horizon;
        let all_live = vec![a, b_live];
        assert!(
            finalizes_pos_pom(&all_live, &all_live, now, horizon, true, TWO_THIRDS_BPS, 9000),
            "quorum floor over-halts: full participation must still finalize under the floor"
        );
    }
}
