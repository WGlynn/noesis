# Noesis FAQ

*Plain, honest answers to the questions people actually ask. Where something isn't built or isn't solved, this says so.*

---

**Is this just another crypto coin?**
No. Most coins record *who owns what* and let an outside market price the coin. Noesis records *who contributed what value* and prices it on the chain itself. The point isn't a token to trade — it's a way to measure and reward useful contribution that no chain has had before.

**How is a contribution's value actually measured?**
By what later work builds on it. The chain watches the trail of who-built-on-whom and pays you for the real, downstream contribution your work generated — split fairly among everyone who genuinely helped. Useful work gets built on and earns; dead-end or copied work doesn't. It's a market revealing value, not a committee or a fixed formula assigning it.

**Can't people just farm points — spam, fake accounts, friends upvoting each other?**
That's the central design problem (we call it the *contribution consensus problem*: reaching agreement on who contributed what value when there's no ground-truth oracle to check against), and one rule handles most of it: *you're only paid for genuinely new work that others actually build on.*
- Copies and re-posts earn zero (only new contribution counts).
- Spamming variations hits a hard ceiling — volume can't pump your score.
- A ring of accounts citing each other is just value moving in a circle; it produces no *real* outside work building on it, and the chain detects the circulation.
- Splitting yourself across 100 accounts doesn't multiply anything — 100 copies of one idea is still one idea's worth.
These are demonstrated in our tests. The hard case is a group of real, separate accounts building on each other's worthless work without a circle: the record alone can't tell that apart from real collaboration. Closing it needs signals from outside the graph (independence that costs something to fake, and a usefulness test the contributor can't move); that work is designed and partly measured, not built. The harder, *unsolved* version — judging subtle real-world quality un-gameably at scale — is the open problem (see below).

**What stops rich people from taking over, like in proof-of-stake?**
Your standing (voting weight) is **soulbound** — earned by contribution and impossible to sell or buy. Finality takes two keys: contribution carries two thirds of the vote and stake one third, each counted as a share of its own side, and each side must bring at least half of its own weight. So money can't finalize without contributors, and contributors can't finalize without stake. At genesis, before any contribution has vested, stake finalizes alone. You can buy *storage* on the chain, but you can't buy the decision. "You can buy storage; you cannot buy consensus." That single split is what keeps it from collapsing into "whoever has the most money wins."

**How is this different from Bitcoin, Ethereum, Bittensor, or Deep Funding?**
Bitcoin/Ethereum secure *ordering* and leave value to an outside market. Bittensor and similar reward *output quality*, but by subjective peer/validator agreement (and reward tends to follow purchased stake). Deep Funding scores a dependency graph but as an off-chain funding split, not consensus. Noesis is the one that makes an *objectively measured contribution value* the thing consensus itself is about. (The full whitepaper has the detailed comparison.)

**Is there a token? How does the money work?**
Tokenomics aren't finalized and this FAQ won't pretend otherwise. What *is* settled: standing is earned, not premined or sold; the builder's early standing will be burned to zero at launch, where anyone can check it on the chain, so everyone's standing starts at zero (designed, not built yet); and one unit of standing equals one byte of storage you can occupy. Separately, a proof-of-work **money layer** is planned — a *proportional*, Ergon-style "energy money" priced by real energy and designed to stay roughly stable, so it works as spendable money rather than a speculation (issuance is built in the reference node; the stability part is designed, not wired in). Note this is the opposite of standing on purpose: standing is scarce and can't be bought; the energy money is elastic and meant to circulate.

**Is this built, or just an idea?**
Both, honestly. There's a working open reference node (in Rust) with hundreds of passing tests covering ownership, the pricing rule, novelty, the anti-spam and anti-ring defenses, dispute-and-slash, and contribution-weighted finality. What's *designed but not yet built*: the learned value-model trained on real-world outcomes, cross-chain merging, and the deploy-time cryptography. We mark built-vs-designed throughout the paper.

**What's the one hard part you haven't solved?**
Measuring the real-world value of a contribution un-gameably, when there's no outside market to price it. Bitcoin dodges this by being about mere ownership. A value chain can't dodge it. Our answer is *not* a fixed formula — any published formula gets gamed immediately — but a judge grown from work that has already settled and frozen before each round, so the work it scores can't bend it, bounded so it can only ever *under*-credit honest work, never forge value. We treat this as the load-bearing open problem, not a solved one.

**Does it compete with other chains?**
No. It's designed to be one node among them: a chain whose relationship to *other chains* is non-zero-sum. Every other chain is in a zero-sum standards war (one wins the slot, the rest lose); a fork *splits* value. Noesis instead *conserves* every chain's contributions in one shared attribution graph — a "reverse fork," where merging in is accretion, not a contest. A chain that reconciles keeps everything it built. The adoption war isn't won, it's dissolved. So other projects aren't rivals to beat; they're the prototypes this was learned from, and the offer isn't "come compete," it's "come join us." (Honest scope: the conservation engine is built and tested in the reference node; the cross-chain adapter that imports a foreign chain is designed, not yet built.)

**How can you credit me if I've never had a wallet?**
You don't need one to be credited. Provenance is a *fact* — "this work came from X" — keyed to an identifier you already have (a code repo, a dataset hash, an email, an ENS name), not to a wallet. So Noesis can attribute the *entire existing contribution graph* — open-source repos, datasets, prior projects — *before* anyone signs up. Onboarding is *claiming what's already provably yours*: the record that the work is yours. It doesn't bring standing with it. Accounts can be bought, so standing starts only when someone on Noesis uses your work. The guardrails: claiming is opt-in, you can disclaim an identifier you don't want associated with you, and nothing is ever paid out on your behalf without your key. (The conservation core for this is built at the reference layer; claiming and the cross-chain side are designed, not yet built.)

**Why does this matter beyond one app?**
A base layer that pays for honesty is inherited by everything built on it. On Noesis, honest finance (real liquidity, honest prices) is what earns, and manipulation — value moving in a circle — earns nothing. Honesty becomes the highest-paying move at every layer, instead of something each app has to promise and police on its own.

**Why "Proof of Mind"?**
Bitcoin's proof-of-work proves you spent energy — a cost that keeps spammers and fake identities out. Proof of Mind keeps them out the same way, with a twist: the "cost" to take part is producing genuine, verified contribution. The unit of work is a block of thought; the proof is that the thought added measurable value.

**Who's behind it?**
Will Glynn, with an AI research collaborator (JARVIS). The collaboration is itself an example of the contribution economy the project describes: a human and a machine producing attributable, provenance-complete work.

---
*Start here: [Noesis for normal people](NOESIS-FOR-DUMMIES.md) · [litepaper](NOESIS-LITEPAPER.md) · [one page](NOESIS-ONEPAGER.md).*
