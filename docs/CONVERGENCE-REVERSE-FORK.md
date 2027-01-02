# Reverse-Fork Convergence — the agnostic contribution-merge substrate

> DESIGN thesis (Will, 2026-06-19). Forward-looking: states a protocol requirement and its rationale,
> not a built feature. Captured in-flight; the merge abstraction itself is unbuilt. PRIVATE / stealth.
> Feeds the whitepaper (novelty capstone + a Draft-1.1 section) and reframes the useful-PoW
> deep-research: Noesis is not another useful-work chain competing to be the one; it is one node in a network of
> contribution chains that reconcile with each other.
>
> **Reframed 2026-10-22 (Will):** not the hub others converge into, but the same node every chain runs,
> down to one personal chain per person; the incentives must bootstrap that network. Wording below
> updated where it implied a hub.

## The thesis

Noesis Proof of Mind must be not only **backwards-compatible** (continuous from genesis, prior blocks
auditable) but **forwards-compatible** in a stronger sense: other useful-proof-of-work / proof-of-
contribution chains should be able to **reconcile with it, and with each other, by reverse fork**. A normal fork *diverges* —
it splits one chain's state into two. A **reverse fork** *converges* — it merges many chains'
contributions into one canonical attribution graph. The abstraction that makes this possible has to be
**inherent** to the protocol, not a bridge bolted on later, so that Noesis can be the chain that
**kickstarts the merger**.

The observation that makes this the right design: the open question hanging over every useful-work
chain is *"which one do we adopt?"* — Primecoin's primes, Folding@home's protein folds, Filecoin's
storage proofs, Gridcoin's BOINC science, Bittensor's model outputs. The answer is **all of them.**
People do not realize it yet because every existing design frames itself as a *competitor* for the one
useful-work standard. Noesis frames itself as the *substrate that attributes them all*. Each chain's
output is a contribution with provenance; a chain that can ingest foreign contributions agnostically,
score them by one value function, and credit them on one canonical graph does not have to win the
adoption fight. It absorbs it.

This is how the ecosystem un-fractures. You cannot force a million chains to adopt one of them; you can
only give them a shared substrate to reconcile through without anyone losing what they built. The
cooperation is **structural, by design, not by policy or social governance**: chains do not agree to
cooperate in a treaty that can be defected from, they merge into a canonical attribution graph because
the mechanism conserves their contribution when they do and fragments it when they do not. A new era
where it is not a million chains competing but a million chains working together, enforced by the
geometry of conserved contribution rather than by anyone's promise.

## Why the existing mechanism already points here

This is not a new mechanism; it is the existing one taken to its limit.

1. **Contribution is conserved and additive along provenance.** Value flows over the provenance DAG
   (the Myerson value of the graph-restricted game). The graph does not care *where* a node originated.
   A contribution imported from a foreign chain is just a cell with a parent edge and a payload; the
   same `v(S)` scores it.
2. **Theft-resistance generalizes from forks-of-us to all-chains.** The whitepaper's §10 argument —
   *copying the network honestly adds the copier to the same attribution graph, so there is no outside
   to fork to; forking becomes contribution* — was stated for derivatives of Noesis. Reverse-fork
   convergence is the same claim for **rival useful-work chains**: importing their contributions
   honestly adds them to the canonical graph. Their value flows *in*, it does not fragment *away*.
3. **Extraction is conserved; here so is contribution.** The companion to "MEV → GEV is conserved" is
   that, on a chain whose object is attribution, **nothing valuable is lost on merge** — every imported
   contribution is documented on the canonical chain with its lineage intact. Positive-sum in real
   time. The merge is not a zero-sum standards war; it is accretion.

## Two levels, one geometry: claimable attribution is reverse-fork at the contributor granularity

The same convergence-by-attribution operates one level down, on *people, repos, datasets* rather than
chains. **Claimable attribution** (`internal/thesis/DESIGN-claimable-attribution.md`): the entire
pre-existing contribution graph — every OSS repo, dataset, juror — is attributed by identifier (repo URL,
juror ID, content-hash, ENS, email) *before anyone has a wallet*; onboarding is *claiming what is provably
yours*, so credit precedes adoption. A foreign chain's contributors, or the whole OSS world's
contributors, are credited by identifier and onboard by claiming. **Absorb by attribution, converge by
claim** — the chain-agnostic contribution adapter named below (foreign unit → provenance-bearing cell) and
the identifier→wallet claim are the *same import interface seen from the two ends*. Reverse-fork at the
chain granularity and claimable attribution at the contributor granularity are two radii of one fold.

Consent guardrail (carries with the claim, both granularities): provenance is a fact recorded without
anyone's permission; claiming is opt-in and brings *no standing in* (standing starts when someone on Noesis uses
the work, decided 2026-12-28), with a right to disclaim an identifier and no unconsented payout. The conservation core is built+tested at the reference layer; the cross-chain
adapter is unbuilt (see Status).

## What the abstraction requires (the unbuilt part, named honestly)

For convergence to be *inherent* rather than a per-chain hack, the protocol needs a **chain-agnostic
contribution adapter** — a first-class import interface, not a bespoke bridge. Concretely:

- **Foreign unit → provenance-bearing cell.** Map another chain's unit of useful work to a Noesis cell:
  its work output becomes the contribution payload; its lineage becomes parent edges; its native
  consensus becomes an *attestation* about that work (an oracle input, not a value claim).
- **One value function over imported contributions.** Foreign contributions are scored by the same
  `v(S)`, never by the foreign chain's own reward (whether the *learned* `v(S)` reliably beats a fixed
  structural proxy is the open moat question — first real-data test null, see `internal/STATUS-LEDGER.md`
  MOAT-1; the merge geometry below does not depend on that resolving). This is the firewall: a chain can
  attest *that* work happened; only Noesis's measurement decides *what it was worth* on the canonical graph. A
  flood of low-value imported work saturates exactly as a domestic flood does (temporal novelty +
  geometric damping), so importing cannot pump standing.
- **Cross-chain temporal novelty / dedup.** First-to-cover must hold across chains: the same
  contribution arriving from two source chains is credited once, to the earliest provable commit. The
  commit-reveal order is the canonical clock; imports carry their source timestamp as evidence, subject
  to the same novelty rule.
  (Superseded 2027-01-02: it is still credited once, but split between everybody who locked in before it was public, not
  given to the earliest. `DESIGN-pay-what-it-added.md`.)
- **The import boundary is an airgap, and must be treated as one.** Trusting a foreign chain's
  attestation is exactly the blockchain-vs-reality airgap. The adapter does not assume foreign
  honesty; it bonds and disputes imported attestations like any other value claim, and the HodgeRank
  residual flags a source chain that injects manipulation (harmonic circulation across the import
  edges). Convergence does not import another chain's trust assumptions; it re-measures.

## Why Noesis is the focal convergence point

A convergence substrate only works if it is the *obvious* one to converge on — the Schelling point
(whitepaper §5.2). Two properties make Noesis focal here: it is **agnostic** (it privileges no source
chain's notion of useful work; it attributes all of them), and it is **open** (an extractive or
black-box merger gets forked away from). Being first and being the agnostic merger compound: the
canonical chain everyone's contributions already land on is the one new contributions land on too. The
honesty that secures the chain is the honesty that makes other chains willing to reconcile with it.

## Why this only works on a value chain (the research connection)

The 2026-06-19 novelty audit (`research/RELATED-WORK-NOVELTY-AUDIT-2026-06-19.md`) confirms claim (a) —
endogenous on-chain value *measurement* as the consensus object — is novel against the useful-PoW /
PoUW / Bittensor corpus. That novelty is precisely what makes agnostic merge *possible*. A possession
chain cannot losslessly merge another chain, because its value is exogenous: it is priced off-chain by
a market, so there is no on-chain quantity to carry across the merge, only a token whose worth resets
to whatever the destination market says. Bitcoin cannot absorb Primecoin's primes; it has no organ for
valuing them. Noesis measures value endogenously and conserves it along provenance, so a foreign
contribution arrives as an attributed cell whose worth is recomputed by the *same* `v(S)` and credited
on the canonical graph. Endogenous measurement is the merge organ. Convergence is the ecosystem-scale
payoff of the same property that makes the single chain novel.

## Prior art we already built (VibeSwap) — substrate-port, not green field

The merge abstraction is already scaffolded in VibeSwap's post-LayerZero canonical-messaging stack.
Port per component ([[substrate-port-pattern]]):

| VibeSwap artifact | What it gives | Verdict for the merge primitive |
|---|---|---|
| `contracts/messaging/SupplyAccountant.sol` | Per-source-chain inbound/outbound accounting + a batch supply invariant; treats each source chain as an **oracle**, not as truth; the destination invariant catches a forged attestation before mint | **DIRECT-PORT** — this is the "conserve value across a merge without trusting the source's valuation" core |
| `contracts/messaging/VibeSwapCanonicalToken.sol` | One canonical issuer, identical bytecode per chain, burn-and-mint with nonce replay-protection + a `reissue` liveness path | **REINTERPRET** — merge = burn-on-fork / mint-on-canonical; the math is the cross-chain transfer math |
| `docs/architecture/fractal-fork-network/...` §4 Reconvergence | The merge *topology*: state-hash alignment → N-block consistency → Shapley-distribute accumulated value to contributors → fork self-destructs, traffic redirects to parent | **REINTERPRET** — this is the reverse-fork convergence gate; swap "liquidity pools" for "ledger/attribution state" |
| `docs/research/papers/post-layerzero-canonical-messaging.md` §4/§7/§10 | The total-supply invariant, the validator-as-attestation (not truth) layer, soft-vs-hard finality tiers | **DIRECT-PORT** — the verifier/finality model for accepting provisional foreign state |

What is genuinely missing (build, against the stated interface): a chain-agnostic **contribution
adapter** (foreign unit → provenance-bearing cell), **cross-chain temporal-novelty/dedup** (first-to-
cover across chains), and the **convergence-detection gate** (invariant-holds-for-N-blocks → merge).
The first two are Noesis-specific; the third is `SupplyAccountant.checkInvariant()` over a window.

## Exit is not merge

A fork that leaves does not need the cross-chain dedup above. Two separated chains that each price a
contribution by their own downstream use are not double counting, the way two ecosystems can both depend
on one library. Dedup and import attestation are needed when chains merge back (this document's thesis)
or when one chain honors the other's standing, so the unbuilt pieces block the merge thesis, not exit.
The exit side, a fork that keeps the record (credit) and can revoke evidenced captors' finality weight
(franchise), is written up in `SECURITY.md` section 5, "fork as exit: credit vs franchise" (2026-10-20).

## Status

DESIGN / forward-looking. The convergence claim is a positioning and architecture thesis; the adapter,
cross-chain novelty, and import-attestation dispute path are unbuilt and named here so the build is a
drop-in against a stated interface, not a retrofit. Next: a minimal adapter spec for one concrete
source chain (the cheapest honest import — a chain whose unit already has clean provenance), to make
the abstraction concrete before it is generalized.
