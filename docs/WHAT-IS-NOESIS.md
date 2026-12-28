# What is Noesis?

Noesis is an open source blockchain where most of the vote is earned by contributing, instead of bought with stake or energy. Code and docs: https://github.com/WGlynn/noesis

## The problem

Normal consensus only has to agree on the order of transactions. Noesis also has to agree on what a contribution is and what it's worth, with nobody in charge of deciding. We call this contribution consensus.

## How it works

You record a piece of work on the chain: code, research, a dataset. Every node runs the same public rule over the same history and gets the same score for it with no committee involved. The standing you earn can't be sold or transferred.

Today that rule only checks whether the work is original. The plan is to judge what it's worth by whether independent people end up using it, with disputes for the cases that need judgment.

## Why it matters

The goal is that money alone can't take it over, so even an attacker would have to do useful work first. Credit should also flow back to the people whose work everything else is built on.

## Where it stands

It's built in Rust on the Cell model from Nervos CKB, with the on-chain rules as RISC-V scripts in CKB-VM.

- **Works today:** a single-node devnet that records, scores and finalizes signed contributions, plus tested reference code for the vote and for disputes.
- **Not built yet:** a public testnet, and judging worth on the live chain.
- **Still unsolved:** telling real work from a careful fake. In our own simulation, the record alone couldn't separate the two. It likely takes outside evidence, like use by people with no tie to the author.
