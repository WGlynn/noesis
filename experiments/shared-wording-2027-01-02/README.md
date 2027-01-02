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

## Real text by different people (same day)

Paragraphs from Noesis, the OPH repository and 181 Rust package READMEs. Scripts `real_projects.py`, `attack.py`,
`onesource.py`; output `real_projects.out`. The texts are other people's, so they are not copied here: put them in `txt/` as
`noesis.md`, `oph.md`, `crates.md` and `background_noesis.md` (our `docs/research/`).

5. **The loss is worse between real projects, not better.** At four bytes honest text keeps 43% to 57% after one merge of 20
   paragraphs, and 13% against a record of 2,000. This is the same problem as the late arrivals test of 2026-12-30.
6. **Skipping common wording is not enough.** It keeps 97% at 20 paragraphs but 61% at 2,000.
7. **Longer pieces hold up but miss edited copies.** Five words in a row: honest text keeps 100% at 2,000; a copy with every
   fifth word changed also earns 100%.
8. **Two checks together do better than any one piece size.** Score newness with five words in a row, and flag a copy by its
   four-letter overlap with ONE earlier work instead of with everything. At a 50% line set beforehand: 0 of 120 honest texts
   from other projects flagged, 7% from the same project, and every copy with up to one word in three changed.
9. **What still gets through:** a copy with every second word changed (0% flagged), and a text stitched from five works with
   every fifth word changed (0% flagged, 99% new). Full rewording was not tested and would pass too.

Comparing against single sources is how plagiarism checkers commonly work; nothing here is claimed as new. It is not adopted:
changing the score is a consensus change.

So a split fits whole works that pass the access test, not phrases, and it still rests on telling people from names,
which is open.

Limits: points 1 to 4 use seven works a side; 5 to 9 use English technical prose only, no code and no other language. All of it is
a copy of the scoring idea and not the node's code. Point 4 is arithmetic,
not a measurement. The five-word measure is not proposed here, only compared.
