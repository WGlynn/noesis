# DESIGN: count each piece once (repeats inside one submission)

> Status: 🟡 designed, 2026-12-26. Not built and not switched on. The gap is pinned as a passing test of
> today's behavior in `node/tests/semantic_floor_gaps.rs`. It is a consensus rule, so turning it on needs a
> versioned constitution change.

## The gap

Novelty scores a cell by its 4-byte windows that no earlier cell contained. "Earlier" means earlier cells: the
seen set grows only after the whole cell (`node/src/lib.rs`, `temporal_novelty` and
`temporal_novelty_with_similarity_floor_q16`). So a window that repeats inside one cell is paid every time.
One cell holding a single repeated letter earns full standing per byte.

## The rule

Count distinct windows: `novelty = unique_total - overlap_unique`. The similarity floor does not change.

- Node: replace `cov.iter().filter(..)` with `covset.iter().filter(..)` in the novelty count.
- On-chain mirror (`onchain/noesis-core/src/lib.rs`, `novelty_with_proofs`): add 1 instead of `mult` for each
  absent window. It already sorts windows into unique keys and carries one proof per key, so the proofs and
  their size stay the same.
- The content nullifier keeps its counts. It identifies content; it does not score it.
- Gate: a constitution field, off by default, so existing chains replay unchanged. Node and script must
  switch at the same height. Fixtures and parity tests need a second set for the new rule.

## Why this shape

Without the similarity floor, the total over a sequence of cells is exactly the size of the union of their
window sets. The order of the cells and the grouping of the same windows into cells cannot change it. Cutting
one text into pieces only loses the windows that cross a cut, at most three each. With the floor on, a cell
over the line drops to zero, so packaging can only lose. Today the same source code scores 1.0000 per byte as
one cell and 0.0629 in 500-byte cells: standing depends on how work is wrapped.

## Measured (real crate, floor 0.95, standing per byte)

| Content | Today, one cell | Today, 500-byte cells | Count once, one cell | Count once, 500-byte cells |
|---|---|---|---|---|
| One repeated letter, 1.47 MB | 1.0000 | 0.0003 | 0.0000 | 0.0000 |
| Salad of 20 words, 1.47 MB | 1.0000 | 0.0006 | 0.0004 | 0.0003 |
| This repo's `node/src`, 1.47 MB | 1.0000 | 0.0629 | 0.0661 | 0.0581 |
| Three of this repo's documents, 114 KB | 1.0000 | 0.2141 | 0.2047 | 0.2031 |
| Base64 noise, 1.47 MB | 1.0000 | 0.9519 | 0.9574 | 0.9518 |
| Random bytes, 1.47 MB | 1.0000 | 0.9938 | 0.9998 | 0.9938 |

## Size limits today

The 1.47 MB in the table is the size of this repo's source, used so that the rows compare. It is not a protocol
limit. What the code has:

- The HTTP endpoint reads at most 160 KiB per request (`node/src/rpc.rs`, `MAX_BODY`), signature included, so a
  cell sent that way must be smaller.
- A peer message holds at most 16 MiB (`node/src/net.rs`, `MAX_FRAME`). Its comment says blocks have no known
  size bound yet.
- **Gap:** we found no consensus rule that bounds the size of one cell. A block producer is therefore not held
  to the HTTP limit, and a cell far above 160 KiB can reach other nodes inside a block. Not yet reproduced
  end to end.

- **Gap:** memory per byte is high, and accepted content is never dropped from the novelty index. One 70 KB
  cell of noise leaves 206 MB in the node; 61 KB of our own prose leaves 51 MB. A repeated letter leaves almost
  nothing, because it has one distinct window. Details in `SECURITY.md`.

A size cap would bound how much one repeated-letter cell earns, but not remove the gap: any cell under the cap
still earns full novelty per byte. Counting once removes it at every size.

## What it does not do

- **It does not stop noise.** Random bytes keep nearly full credit, while real code drops to about 0.07 as one
  cell. In that packaging the gap between noise and honest work gets wider, not narrower. An attacker who loses
  repeats can switch to noise for free.
- **It lowers honest scores too.** Taken alone, each source file loses 37% to 90% of today's score (median
  67%), because real code repeats itself. Relative standing between contributors will shift.
- **It does not measure worth.** Distinct bytes are not useful bytes.

So this closes the cheapest door and makes the score independent of packaging. It should not be read as a
defense on its own. The defense has to come from what happens after submission: novelty gives a record, and
weight waits for independent use (`ARCHITECTURE.md`, value measure).

## Before it is switched on

1. Decide whether standing should come from novelty alone at all. If weight waits for independent use, this
   rule matters mainly for the record.
2. Measure the shift in standing on a real multi-contributor history, not only this repo's source.
3. Port both sides together and extend the parity tests.
