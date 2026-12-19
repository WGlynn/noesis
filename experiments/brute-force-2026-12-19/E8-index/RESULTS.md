# E8 results: faking a transfer test vs doing the work (2026-12-19 ~16:40 CT)

> **Same-day review (REVIEW-round2.md) supersedes the headline here:** the 10-100x range holds only at a key-to-skill cost ratio of 0.1; 'knowledge is generative' is built into the cartoon; known as benchmark contamination.

PREREG.md sha256: a4ebb465087e1e3ce2df92e254e6ec9a498299973917b4d5382247b8124337e9. Script: e8_calc.py
(deterministic). Raw: results_raw.txt.

## Honest floor first
A combinatorial cartoon: skills as sets, tasks as 3-skill conjunctions, answer keys that solve exactly one task.
Real knowledge is partial and noisy, and for code an "answer key" may cost nearly as much as solving the task, which
would make faking harder than shown here. It isolates one thing: why knowledge beats lookup tables.

## Verdicts
- **H1 (predictable tests are cheap to fake, R < 0.1): SUPPORTED except one boundary cell** (S = 12, c_key 0.1 gives
  exactly 0.100). Everywhere else R is 0.001 to 0.04.
- **H2 (fresh tasks make faking cost > 10x real work at S = 30 and 100): PARTIAL.** S = 100: R = 101. S = 30:
  R = 8.1, just under the bar.
- **H3 (leaks make faking cheap, R rising with pool size; R > 1 at P = 1000, S = 30): SUPPORTED** (R = 2.0).
- **H4 (small domains can be keyed even with fresh tasks): SUPPORTED** (S = 12: R = 0.11 to 1.1).

## Reading
Real knowledge is generative: m skills solve C(m,3) tasks. An answer key solves one. So with fresh tasks drawn from
the whole space, the cost of faking grows roughly with the square of the domain size while real work grows
linearly, and faking a large domain costs ten to a hundred times more than learning it. That is the index property
in numbers: the only cheap way to pass is to have the thing being measured.

The catch is the task source. A leaked pool of P tasks caps the cost of faking at P/2 keys regardless of domain
size: with S = 100, a leaked pool of 1,000 tasks makes faking cheaper than real work (R = 0.6). Domain size does
not protect a test whose tasks can be listed in advance. So the index route anchors independence only if tasks are
generated fresh from a combinatorially large space and never drawn from a fixed, leakable bank. That turns P2 (who
decides) into a narrower, concrete requirement: an unpredictable task generator nobody can enumerate in advance.
