# DESIGN: make the sale buy nothing (closing the account-sale and rental airgap)

> Status: design decision, adopted 2026-12-19 (Will: "the combination thing all 4 this is the way").
> Documentation first: the code changes it implies are pinned, not started (Will 2026-12-19: "the code will be
> affected but we can put a pin in that for now"). Two of the four parts are built in the reference node; one is
> designed and not wired; one is not designed yet. Status marks: ✅ built · 🟡 designed · 🔬 open.

> **Review, same day (devil's-advocate subagent; the code findings re-checked by hand): the headline overclaims.
> Read this doc as a direction under review, not a closure.**
> - **Part 2 is weaker than stated.** A buyer can burn the cold key. Cold operations accept any unused index up
>   to the last (`identity_key.rs:383`, floor check `:558`, floor set to `j + 1` at `:605`), and unlike the hot
>   key (`ROTATION_LEAF`, `:111`) no cold leaf is reserved, so operations at the last indices push the floor past
>   the end and no cold operation is ever valid again. An escrow can release payment once that is visible on
>   chain. And a freeze stops new credit only: finality weight never reads key cells (`identity_key.rs:12-13`;
>   a test asserts the same finality weight with and without key operations, `:1727-1730`).
> - **Part 4 is not a defense against a sale.** The floor does not care who holds the weight (with both sides
>   present: `a + 2b >= 2`, `a >= 1/2`, `b >= 1/2`, `runtime.rs:1915-1917`). A bought bloc adds to honest voters;
>   it only sets how large a bloc must be to matter, and a bloc over half the standing can halt finality by
>   abstaining.
> - **Part 1, as described, turns a sale into a subscription**, and shifts relative share toward always-on,
>   capital-funded contributors (shares are relative). The `Decay` op takes any amount with no schedule
>   (`lib.rs:676`), so wiring it means designing it from scratch.
> - **Prior art not cited below:** Dark DAOs (Daian, Kell, Miers, Juels, 2018); Complete Knowledge (Kelkar et al.,
>   CCS 2024, ePrint 2023/044); Liquefaction (Austgen et al., 2024, arXiv 2412.02634). Keys generated or
>   encumbered in trusted hardware leave the seller no copy and defeat key-change defenses, MACI's included.
>   Their proposed countermeasure, proofs of complete knowledge, is a candidate fifth part.
> - **Honest restatement until revised:** the four parts raise the cost of a naive sale; a prepared buyer pays
>   little extra, and rental stays open.

## The problem

Standing in Noesis is soulbound. The type script makes reassigning it to another identity unrepresentable, so
standing cannot move on-chain. That much is built and tested. What no protocol can stop is the holder handing
over the keys, or keeping the keys and voting the way someone pays them to. Keys are bytes. This is the airgap
between the chain and the people behind it, and the repo has recorded it honestly as an open residual
(`VIBESWAP-THESIS-FIDELITY.md` rule 6; `anti-plutocracy-attack-surfaces-2026-07-17.md`, Surface 1).

## The decision

Do not try to prevent the sale. Make the sale, and the rental, buy nothing. Four parts, each closing a different
exit. The first two carry an outright sale; the last two carry renting and finality. Beyond these four, further
measures are redundant.

### 1. Standing tied to behavior 🟡

A bought account should be a depreciating asset. If standing decays unless its holder keeps contributing, a buyer
gets only the voice they themselves keep earning, and at that point the buyer really is the contributor. Nothing
was bought.

The principle that keeps this consistent with the rest of Noesis: **pay has no clock; voice does.** Pay is for what
a contribution did, and later use pays early work the same as recent work. Standing is a voice in running the
ledger, and a voice should belong to the mind that is present now. The cost is deliberate: a contributor who
stops loses voice, never pay.

Where it stands: the soulbound standing-cell spec already has a `Decay` transition
(`node/src/lib.rs:661`, applied at `:676`), but finality weight does not use it. `finality_pom_weight`
(`node/src/runtime.rs:1304`), as read on 2026-12-19, is the cumulative `NoveltyOracleV0` sum over every cell past
the vesting cliff and not refuted (the genesis cell unscored when configured), with no decay. Wiring it is pinned code work. It also answers a question already open elsewhere: the
anti-plutocracy review lists "standing decay?" under intra-dimension concentration (residual 2). One mechanism
serves both.

### 2. The cold key ✅

Every v2 identity (identity = H(hot root, cold commitment)) has a cold key that is the root of trust (`ARCHITECTURE.md`, "Identity keys"). It can freeze the
identity at once and recover it after a delay of `key_change_delay_blocks` (`node/src/runtime.rs:225`). The cold
commitment is fixed at birth (`Record::birth`, `node/src/identity_key.rs:162`; it is part of the identity hash)
and no operation changes it. So a seller who kept a copy of the cold key keeps the power to freeze and reclaim the
account for its whole life, and a buyer can never revoke that copy. Every sale stays exposed to the seller.

This is weaker than MACI's version and should be described that way. MACI's key change is secret, so a buyer
cannot see the defection. A freeze on Noesis is public, which makes it a standoff a buyer can price, not an
invisible retake. It raises the cost and risk of a sale; on its own it does not close it. Making key operations secret would
cut against a public chain anyone can verify, so the gap is closed by pairing instead: with part 1, even a buyer
who wins the standoff holds a voice that fades unless they do the work.

### 3. Secret ballots for governance votes 🔬

Renting does not need a key transfer: the holder keeps the keys and votes as paid. The standard answer, and the
answer to the p+ε bribe for governance, is a ballot the briber cannot check: encrypted votes with key change, as in
MACI. If a buyer cannot verify how the holder voted, a rental contract cannot be enforced.

Where it stands: not designed for Noesis. It attaches to the governance vote-counting layer, which is itself
deferred (`DESIGN-governance-authority-tiering.md`). It does not carry over to finality, whose votes must be public.

### 4. The anti-concentration floor ✅

For finality, each of PoS and PoM must independently supply at least `MIN_DIM_BPS` of its own dimension
(`node/src/runtime.rs:1864`), and no amendment may weight capital above contribution (`check_mix`,
`node/src/amendment.rs:309`). A bought or rented bloc of standing therefore matters only if it clears the floor
of its dimension; below that, it cannot finalize anything on its own or with capital alone.

## What this does not close

- **Renting finality votes.** Finality attestations are public, so a briber can verify them. Parts 1 and 4 make
  it expensive (the rented holder must keep contributing, and the bloc must clear the floor) but do not dissolve
  it. It belongs to the same family as the first open problem: independence that costs money to fake. 🔬
- **The two open problems** (an independence signal that costs money to fake; who decides a dispute when the
  deciders could be the judged) are separate. This decision closes the sale-and-rent surface, not every surface.

## Pinned code work

1. Decide what decays and on which clock (work clock or blocks; a half-life or a window), and wire decay into
   `finality_pom_weight`. Pay paths stay untouched.
2. Secret-ballot design for the governance vote-counting layer, when that layer is built.
3. No change needed for the cold key or the floor.

## Public-claim rule

Wherever "standing cannot be bought" is said, say both halves: the sale cannot be prevented, and the design aims to
make it buy nothing (today the parts only raise the cost of a naive sale; see the review at the top), with the per-part status above. Never round parts 1 or 3 up to built.
