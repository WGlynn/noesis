# Shared wording when two records merge (2027-01-02)

Question, from Will: if two networks merge their records and share wording nobody copied, is that plagiarism, a
coincidence to split, or something else? The proposal it tests is section 4 of `docs/DESIGN-layer-map.md` (Will's
coalition idea of 2026-10-22, with Boardy's push to make the split the default).

Two toy networks of seven works each, paragraphs taken from ARCHITECTURE.md and SECURITY.md at 4f1cc063. Run
`python shared_wording.py` here; output in `shared_wording.out`. Nothing is copied unless a line says so.

1. **Most shared wording is neither.** The score compares pieces of four bytes, so ordinary English overlaps. After a
   merge one side keeps as little as 45% of its score. Comparing five words in a row, both sides keep 96% or more.
2. **Longer pieces are easier to dodge.** Change every fifth word and a copy counts as 100% new at five words, 42% at
   four bytes.
3. **Never split per phrase.** With four-byte pieces, one person posting the same work under 10 names gets 279 instead
   of 144, all of it taken from people who share ordinary wording. With five words nothing is shared, so nothing is gained. When
   the first one takes it, the total stays 280 under any number of names.
4. **Splitting a whole work by head needs one head per person.** All committed the same work unseen: a rival using 9
   names leaves the honest person 10%.

So a split fits whole works that pass the access test, not phrases, and it still rests on telling people from names,
which is open.

Limits: seven works a side, one kind of text, a copy of the scoring idea and not the node's code. Point 4 is arithmetic,
not a measurement. The five-word measure is not proposed here, only compared.
