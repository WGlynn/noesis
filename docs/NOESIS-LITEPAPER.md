# Noesis Litepaper

### Proof of Mind: a value chain for verified contribution

*The short version of the full whitepaper — the whole idea, none of the heavy math. For builders, partners, and anyone deciding whether to look closer.*

---

## The idea in one line

Bitcoin built the missing piece that let a market for **trustless ownership** exist. Noesis builds the missing piece that lets a market for **contribution** exist: a chain where useful thinking is measured, owned, traded, and used to secure the network — instead of wasted energy.

## The problem

Everyone believes Bitcoin rewards valuable work. Really it rewards *spending* electricity — and that cost is doing a real job: it keeps spam and fake identities out of a network with no one in charge. What it doesn't do is ask whether anyone created anything *worth* having; the work's value is set elsewhere, by an outside market. That was the right design for what Bitcoin is: a chain about *who owns what*.

But it leaves the most important quantity unmeasured: **how much each participant actually contributed.** No chain has measured that, and not for lack of trying. A possession chain never has to — the market prices its coin for it. A value chain has to do the measuring itself, and that is genuinely hard.

## The core move

**The chain becomes the market it was missing.** Instead of asking a committee or a fixed formula "what is this contribution worth," Noesis lets the market reveal it the way every market reveals value — through **what later work actually builds on.** Your contribution's price is the real, downstream work that flows back along the trail of who-built-on-whom. Useful work gets built on and earns; dead-end work doesn't.

That one quantity — **novel realized downstream contribution along provenance** — is the whole engine. Everything else follows from it.

## Why earlier "useful" chains didn't crack this

Projects that tried to put proof-of-work to real use — finding primes, folding proteins, storing files — made the *work* useful, but useful to someone *outside* the chain. The chain itself still couldn't read that work to price or secure itself, so it fell back on a hard puzzle or an outside market for its value. Their usefulness was **exogenous** — it lived outside the system. Noesis's usefulness is **endogenous**: the contribution's value *is* the chain's own currency, the thing it runs on. Useful proof-of-work made the work matter to the world; Proof of Mind makes it matter to the system.

## How it works (plainly)

1. **You contribute a block** — an idea, a fix, a piece of work — with its inputs recorded, so *how* you got there is provable.
2. **It gets its place in line before anyone reads it** (commit-reveal ordering). The hiding phase, where you lock the content first so nobody can front-run your authorship, is designed, not built yet.
3. **It's priced** by the realized downstream flow it generates, split fairly among everyone who genuinely contributed (a cooperative-game rule called the Myerson value — fair credit along the lines of who built on whom).
4. **That price becomes two things:** a **soulbound standing** (your Proof-of-Mind score — reputation and voting weight you earn and *cannot sell*), and a **transferable state-capacity** (storage you can trade like a commodity).

> **You can buy storage; you cannot buy consensus.**

## Why it's hard to game

It's all one rule — *pay only for novel realized downstream contribution* — wearing four faces:

- **Novelty** — you can't be paid twice for the same coverage. Copies and re-posts earn zero.
- **Saturation** — a finite outcome can only be built on so much, so flooding the system with variations hits a hard ceiling. Volume can't pump your score.
- **No fake rings** — a collusion ring is just value moving in a circle; it produces no *external* downstream flow, and the same math that prices the work detects the circulation.
- **A bounded judge** — the learned model that helps estimate value can only ever *lower* a score, never invent one. At worst it under-credits honest work; it can never forge value.
- **The open case** — a group of real, separate accounts building on each other's worthless work without a circle: the record alone can't tell that apart from real collaboration. Closing it needs signals from outside the graph (independence that costs something to fake, and a usefulness test the contributor can't move); that work is designed and partly measured, not built.

## The two big claims

**1. It makes cooperation the rational move — by construction.** For a decade, decentralized systems put cooperation in a norm, a regulator, or a vote — all of which can be broken — and every one leaked value through a new hole. Noesis puts cooperation into consensus itself: the layer where everyone is alike (the unsellable franchise) is shared; the layer where they differ (tradable storage) is a market. Cheating isn't punished — it just doesn't pay.

**2. It joins the ecosystem instead of competing with it: a non-zero-sum chain, one node among many.** This is the headline. Every other chain is in a zero-sum war: one wins the standard, the rest lose, and a fork *splits* value in two. Noesis is designed so that its relationship to other chains is *non-zero-sum.* Because value is measured on-chain and conserved along provenance, useful work from *any* other chain can be imported, re-priced by the same rule, and credited on one shared graph without loss — a "reverse fork," where merging in is accretion, not a contest. A possession chain can't do this — it has no on-chain measure of value to carry across. Rival chains don't have to be beaten; they reconcile and keep everything they built. The adoption war isn't won, it's dissolved. **To every other chain, the offer stops being *come compete* and becomes *come join us*.** (Honest scope: the conservation engine is built and tested in the reference node; the cross-chain adapter that imports a foreign chain is designed, not yet built.)

**And the adoption engine falls out of it: claimable attribution.** Because provenance is a *fact* — keyed to an identifier you already have, not to a wallet — Noesis can attribute the entire pre-existing contribution graph (open-source repos, datasets, prior projects) *before* anyone joins. Onboarding becomes *claiming what's already provably yours*; credit precedes adoption and pulls it. What you claim is the record, not standing: accounts can be bought, so standing starts only when someone on Noesis uses your work. It stays consent-first: you may disclaim an identifier, and nothing pays out without your key. This part is designed, not built. The same idea reaches inward too — external data Noesis ingests is itself attributed back to its providers (the first instance being the public dataset used in our own testing).

And it propagates upward: anything built on a base layer that pays for honesty inherits it. Honest DeFi stops being a promise an app makes and becomes the path of least resistance the chain already rewards.

## Consensus, briefly

Finality takes two keys: contribution carries two thirds of the vote and stake one third, each counted as a share of its own side, and each side must bring at least half of its own weight. So money can't finalize without contributors, and contributors can't finalize without stake. At genesis, before any contribution has vested, stake finalizes alone. Mining is kept off the finality path: it keeps blocks flowing, prices fake accounts, and makes the money. Neither mining nor staking earns standing or touches value-history. Contribution carries the larger share; neither side decides alone.

And proof-of-work isn't wasted here — far from it. It runs a separate **energy money**: a *proportional*, Ergon-style coin priced by real energy, designed to stay roughly stable and be *spent*, not hoarded. That's the one thing proof-of-work does best — act as an energy oracle, turning electricity into sound money. So the three layers are economic opposites that fit: **PoM** is scarce, inelastic, unbuyable standing that carries most of the finality vote; the **energy money** is elastic and made to circulate; **stake** is the stakeholders' voice. Each does only its own job. Using proof-of-work isn't a weakness — it's part of why the whole thing holds together.

## Honest status

We mark what's built versus what's designed. **Built and tested** in an open reference node: ownership, commit-reveal ordering (the hiding phase that makes authorship un-front-runnable is designed, not built yet), the synergy pricing, novelty, the anti-flood and anti-ring defenses, the bounded judge, dispute-and-slash, and Proof-of-Mind-weighted finality. **The one hard, unsolved piece:** teaching the value-measure to judge real-world contribution un-gameably at scale. We treat it as the load-bearing open problem, not a solved one. The plan isn't a fixed formula — those get gamed the day they're published — but a judge grown from work that has already settled and frozen before each round, so the work it scores can't bend it.

---

*Easier: [Noesis for normal people](NOESIS-FOR-DUMMIES.md). Deeper: the full whitepaper (with the math and the measured results).*
