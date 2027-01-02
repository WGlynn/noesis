# Noēsis

### Every blockchain is fighting the same war: to be THE chain. Noesis is designed to end it, not win it.

Other chains compete winner-take-all to be the money, the standard, the one that wins. Builders pick
sides. Communities split in forks. Rivals claw at the same liquidity and attention. Underneath the
"we are all cooperative" branding, the base game is zero-sum, and most of the value created is just
value moved around, or burned outright.

Noesis changes what is being competed for. Its consensus does not reward owning a scarce slot. It
measures **contribution**, and contribution adds up instead of running out. So Noesis is not the chain
that wins. It is one node in a network of contribution chains: the same node anyone can run, down to one
chain per person. Chains do not lose to each other. They reconcile, and each keeps everything it built.
We call joining a **reverse fork**: merging in instead of splitting off. The incentives have to make
that worth doing from the first node on.

Because the network is positive-sum, being beaten to market by a similar enough idea is not a loss. If
its chain can reconcile with ours, it is one more node, and adoption gets easier for everyone. That
holds only once the reconciliation spec is public and the adapter that runs it exists, and neither does
yet (see status below). It is a direction, not a shipped result.

**And your contribution is already here.** Noesis maps the existing contribution graph, every
open-source repo and every contributor, before anyone joins. You do not start from zero. You claim what
is provably already yours. Claiming creates your wallet, so adoption is built in, and because you can
only claim what you actually did, it pulls real builders, not airdrop farmers. Credit comes first, and
pulls adoption behind it.

Underneath, it is a **Proof-of-Mind value chain**: blocks are owned, value flows along the graph of
what builds on what, and the right to finalize is earned by demonstrated contribution rather than
bought with capital. It prices *minds*, not hashes or stake.

---

## What is real today (we tell you out loud)

The most important thing a young protocol can be is honest about its own status. Here is the exact line
between what is built, what is designed, and what is still open. A single status ledger is the authority. The honest overall claim is monotone progress on an open problem, not a
solution: the first testable claim is contribution where the counterfactual can be run (code first), widening as
measurement improves (`docs/REVIEW-2026-10-19-ledger-explainer.md`).

- **Built and tested** at the reference layer: the contribution-conservation core (value flows along
  provenance; sybil, padding, and *cyclic* collusion drive to zero — but a competently-built *acyclic*
  wash does not, and is the named open problem below), Proof-of-Mind weighted finalization, the
  dispute and slashing mechanics, and the on-chain rules running as type-scripts inside CKB-VM. The
  Rust implementation is exercised by **801 tests** (2027-01-02): 480 in the node library, the rest in
  integration suites (two-node join, durable restart, reorg rollback, header binding), the on-chain
  scripts run in CKB-VM, and the shared core. Some of them pin known open gaps (`SECURITY.md`).
- **Designed, not yet built**: the cross-chain *reconciliation adapter* that actually lets another chain
  reverse-fork in. The non-zero-sum claim is a design thesis resting on a built conservation core and an
  unbuilt adapter. Claimable attribution is likewise designed: provenance is a fact, a claim brings
  no standing in (that starts when someone on Noesis uses the work), there is an explicit right to disclaim, and no
  unconsented payout.
- **Open, sharpening**: where value is scored by a *learned* function, the story has moved. On
  DeepFunding jury labels, a learned measure over graph-topology features came back **null** (both the
  quick proxy and the faithful set-level provenance-DAG port, ~0.54 vs a 0.50 floor). But a
  **rich-feature** judge — real repo popularity, age, and funding history — does predict jury
  preferences better than the graph-topology null. On the honest **repo-disjoint** split (no repo
  shared between train and test) it generalizes at **~0.60** — above the 0.50 floor and edging the 0.54
  structural null, but a *modest, popularity-driven* margin (the 0.68 pair-split figure was partly
  repo-overlap inflation; `data/deepfunding/RESULTS-RICH-JUDGE.md`). And predicting *honest* labels
  still does not test the *adversarial* un-gameability the moat actually claims — which rests on the
  structural defense (built and tested). Net: a **modest real signal above the null**, popularity-shaped
  — *upside, not the moat*; the moat itself is the structural defense, unchanged.
- **Open, and now named at the root**: the deepest question is *discernment* — telling a genuine
  contribution from a **wash**: cheap, genuinely-distinct minds building on each other's worthless work.
  We measured it honestly, and **no purely structural signal separates a competent wash from a real
  collaboration** (it is the troll/bot problem in a new setting; `node/examples/wash_sim.rs`). So closing
  it needs two things from outside the graph: independence that costs something to fake, and a worth test
  the contributor can't move. The incentive side is a *periphery*: value vests only on real use by capital-independent minds, a carrying cost prunes patient
  farming (the asymmetry is *rent*, not time), and the value model grounds on external use. Priced out, a
  closed wash-ring is negative-EV — but the cheapest real attack is a *semi-funded* ring that rents one
  independent identity and leaks far below any majority, the herding / shared-prior channel is open, and
  the economics rests on an *unbuilt* capital-independence oracle, so the residual is not cleanly
  "51%-class" (`node/examples/periphery_sim.rs`, and the full tally in
  `docs/research/WASH-PROBLEM-INDEX.md`). That
  solution is **designed, with a numeric case** (measured harvest, designed economics) — **not yet
  built.** The measuring side is newer research, designed and partly measured: worth as measured learning
  in a stand-in learner rather than a declared citation, judges frozen before the work they score, and
  anchors layered across resources an attacker can't buy together (`ARCHITECTURE.md`, value measure). We
  would rather show you the honest open problem and its shape than pretend it is closed.

A single-node **devnet** exists: the node serves its own wallet UI, mines and finalizes real signed
contributions, and lets them build on each other — the provenance DAG, visible live. It is a devnet, not
a testnet: other nodes can't yet follow it live, three placeholder validators finalize every block, any
hosted URL may be ephemeral, and JUL on it is worthless by construction (low difficulty). The path from
here follows how other chains launch: a public testnet that anyone can follow and validate (bootnodes,
live block propagation, a faucet, an explorer), then an incentivized testnet where outside operators
test the economics, then mainnet. Decentralized multi-producer consensus is under active build
(designed, with the first increments — a reorgeable ledger and parent-block commitments — shipped). We would rather you back an
honest design than an overclaimed demo.

---

## Why it exists

Bitcoin made *scarcity* objective. It did not make *value* objective: proof-of-work prices energy, not
contribution. Noesis closes that gap. A block's value is sourced from the realized downstream flow it
enables, identity is earned and soulbound rather than purchasable, and finalization takes two keys:
contribution's standing carries two thirds of the vote and bonded stake one third, and each side must
bring at least half of its own weight. The cheapest way to gain influence becomes actually contributing.
The aim is to dissolve attacks rather than patch them; where that is not yet true (the acyclic wash in the
diagram below), we say so.

**Built for an economy after intellectual property.** Intellectual property takes ideas, which anyone can
copy, and makes them artificially ownable so the maker gets paid. Noesis doesn't need ideas to be owned.
What carries the weight is acknowledging where things came from: provenance is recorded, credit flows
along it, and copying is free because an honest copy points back to its source. It is the same split as
the rest of the design: "who made what, and who built on it" is a non-rival fact, so it can live in every
chain at once. The honest edge: today's copy check compares text, so a reworded copy can still slip the
credit. Closing that is the measurement work listed under *What is real today*.

```mermaid
flowchart TD
  CONTRIB["Block of thought (contribution)"] --> VAL["Value: temporal-novelty × learned quality<br/>sybil / padding / cyclic-collusion → 0; acyclic wash: open"]
  VAL --> POM["Proof-of-Mind score<br/>(accumulated synergy value)"]
  POM --> STAND["SOULBOUND standing<br/>consensus weight + right-to-mint"]
  POM --> BYTES["mints TRANSFERABLE state-bytes<br/>medium of exchange (1 state-byte = 1 byte of state)"]
  STAND --> CONS["two-key finalization<br/>(standing 2/3 + stake 1/3, each side at least half its own weight)"]
  CONS --> ENF["The chain disciplines the model"]
  ENF -.-> CONTRIB
  classDef sb fill:#1f2937,stroke:#60a5fa,color:#e5e7eb;
  classDef tr fill:#1f2937,stroke:#34d399,color:#e5e7eb;
  class STAND sb
  class BYTES tr
```

## How it stays honest under attack

Every security-critical input the chain consumes is re-derived from consensus, never accepted as the
transaction assembler claims it. This is the recurring *do not let the attacker choose the input*
invariant. *Cyclic* collusion rings are caught on graph topology alone and slashed; a competently-built *acyclic*
wash is not — no purely structural signal separates it (the open problem named above). Theft is made structurally
hard by commit-reveal timestamp priority: the record exists before any claim, so a fresh identity is
worth zero. The design goal throughout is structural honesty, where dishonesty is unprofitable by
construction rather than discouraged by policy.

## Architecture

```
Execution    on-VM type-scripts (RISC-V / CKB-VM): intake floors, proven novelty, finalization
Value        novelty -> similarity/semantic floors -> realized-flow gate -> priced identity -> dispute
Consensus    PoM-weighted finalization (2/3, retention-decay, quorum floor), AND-composed proof mix
State        Cell model (UTXO-style), sparse-merkle novelty index, commit-reveal ordering
```

The substrate is Nervos CKB's design: Rust, the RISC-V CKB-VM, and the Cell model, with Proof-of-Mind
as the consensus and value mechanism on top.

## Repository layout

```
node/            Reference implementation (Rust, host): consensus, value, dispute, the SMT
                 novelty index, the fixed-point arithmetic cores, and the full test suite.
onchain/
  noesis-core/   no_std verify-side core shared by the node and the type-scripts:
                 ONE source of truth for the arithmetic both sides must agree on.
  pom-typescript/          On-VM intake type-script (novelty/semantic floors, proofs).
  finalization-typescript/ On-VM PoM-weighted finalization (header-sourced `now`).
docs/            Whitepaper, protocol specs, the accessible-tier explainers, positioning.
marketing/       The plain-language pitch (deck, "Noesis for Humans" paper, visuals).
research/        Prototype models (Python) the Rust implementation is derived from.
scripts/         Repo-hygiene tooling (doc-coherence, study guide).
```

## Build & test

```bash
make test        # host suite: node + noesis-core
make fmt         # rustfmt
make clippy      # clippy, warnings-as-errors
make elf         # build the RISC-V type-scripts (nightly + riscv64imac target)
```

The on-VM type-scripts compile to RISC-V and are validated end-to-end against a host harness that serves
the Cell environment, so the same rule produces the same verdict on-VM and off-VM. Cross-boundary
determinism comes from canonical fixed-point arithmetic.

## Start here

- **New to it?** [`docs/NOESIS-FOR-DUMMIES.md`](docs/NOESIS-FOR-DUMMIES.md) and the plain-language
  [`marketing/paper/noesis-for-humans.md`](marketing/paper/noesis-for-humans.md).
- **The pitch:** [`marketing/deck/index.html`](marketing/deck/index.html) (open in a browser).
- **The full design:** the canonical paper [`docs/whitepaper/noesis-whitepaper.pdf`](docs/whitepaper/noesis-whitepaper.pdf) (v5.5); the code-grounded reference is [`ARCHITECTURE.md`](ARCHITECTURE.md). The older markdown edition [`docs/WHITEPAPER.md`](docs/WHITEPAPER.md) lags both in places.
- **The mechanism:** [`docs/POM-CONSENSUS.md`](docs/POM-CONSENSUS.md) and
  [`docs/BLOCK-ECONOMY-SPEC.md`](docs/BLOCK-ECONOMY-SPEC.md).
- **The honest status of every claim:** [`internal/STATUS-LEDGER.md`](internal/STATUS-LEDGER.md).
- **The plan:** [`ROADMAP.md`](ROADMAP.md).

> Naming: **Noēsis** is the network (the act of mind). Consensus weight is **PoM-standing** —
> soulbound and unpurchasable. It mints a separate, transferable state unit, **state-bytes**
> (1 state-byte = 1 byte of on-chain state) — the tradable capacity, never the weight. Core
> inspiration: Nervos CKB.

## License

Noesis is in the public domain, under the [Unlicense](LICENSE): anyone may copy, change, use or sell it,
for any purpose, without asking.

One part comes from other people and keeps its own license: the sparse Merkle tree in
[`onchain/vendor/sparse-merkle-tree`](onchain/vendor/sparse-merkle-tree) is Nervos's, under the MIT license.
The Deep Funding data our tests were trained on is not in this repo; its source and license are recorded in
[`data/deepfunding/PROVENANCE.md`](data/deepfunding/PROVENANCE.md).
