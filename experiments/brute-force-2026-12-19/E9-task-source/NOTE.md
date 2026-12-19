# E9: what an unenumerable task source looks like (literature check + synthesis, 2026-12-19 ~16:50 CT)

Status: a literature check and a design idea. Nothing built or tested. Follows E8: the index route anchors
independence only if tasks cannot be listed in advance.

## The field has already run E8 in the wild
AI code evaluation is the same game: a static benchmark is a leakable task pool, and models get "keyed" on it
through training data. What the field found, as of late 2026:
- Static pools saturate and leak. SWE-bench Verified (500 tasks) was archived as saturated by vals.ai after a 97%
  top score, and OpenAI stopped reporting it, citing contamination and flawed tests (secondary sources).
- **Freshness by time works but runs out.** LiveCodeBench scores a model only on contest problems released after its
  training cutoff, which makes contamination detectable by construction (Jain et al., ICLR 2025, arXiv 2403.07974);
  its last public release covers problems to April 2025, so it has nothing clean for later models. SWE-bench-Live
  (arXiv 2505.23419) keeps adding tasks.
- **Generation defeats keying.** DyCodeEval (ICML 2025, arXiv 2503.04149) generates semantically equivalent variants
  of seed problems; a model fine-tuned on leaked HumanEval data gained on HumanEval but stayed flat across DyCodeEval
  variants. That is E8's result with real models: a key for one surface form does not transfer to a fresh draw.
- **Private held-out sets** (MMLU-CF, SWE-bench Pro) work by trusting whoever keeps the secret, which is P2.

## Synthesis: tests seeded after the contribution is fixed
The three fixes trade off the same way: time freshness needs no trusted party but needs a steady supply of new
tasks; private sets need a trusted keeper; generation needs a generator whose output space is large. A chain can
combine generation with unforeseeability without a keeper: publish the task generator openly, commit the
contribution first, then draw the test tasks from the generator using randomness revealed after the commit (a
beacon, or the commit-reveal secret-XOR that VibeSwap's batch auction already uses for its shuffle). The ring knows
the generator but cannot know the draw, so by E8 it must cover the space, which for a large space means doing the
work. The open parts are real: a generator for useful code tasks whose space is large and whose draws are
meaningful (property-based tests and fuzzing are candidates; downstream builds are another), and keeping the
generator itself from being gamed by contributions written against it.

## Next
E10 relaxes the E8 cartoon (partial knowledge, keys that generalize a little); E11 would prototype a beacon-seeded
property-test draw on one real Noesis module and measure how much an over-fitted contribution scores.
