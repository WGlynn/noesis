# E8 pre-registration: can a ring fake a transfer test without doing the work? (written 2026-12-19 ~16:35 CT, before any result)

## Question
The index route (E6): credit a contribution by how much it improves an independent learner on held-out tasks. A
ring can try to "teach to the test": publish answer keys for the tasks it expects instead of general knowledge. How
does the cost of faking compare with the cost of real work, as a function of how predictable the task source is
and how large the task space is?

## Model (all values fixed here)
- A domain has S skills. A task tests k = 3 skills drawn uniformly; a learner solves it if it knows all 3.
- REAL contribution: teaches m skills (cost 1 per skill). A learner taught m of S skills solves a random task with
  probability C(m,3)/C(S,3).
- FAKE contribution: an answer key for specific tasks (cost c_key per task, c_key in {0.01, 0.1}); it solves
  exactly the keyed tasks and nothing else.
- Test: T = 20 tasks drawn per evaluation. PREDICTABLE: the ring knows the T tasks in advance. LEAKY: it knows a
  pool of P candidate tasks (P in {40, 200, 1000}) from which the T are drawn. FRESH: tasks drawn from all
  C(S,3) possible tasks.
- S in {12, 30, 100}. Target: score at least 0.5 (half of the T tasks solved).
- For each setting, compute the cheapest real contribution that reaches the target in expectation and the cheapest
  fake (key the whole known pool, or the number of tasks needed in expectation under FRESH). Report
  ratio R = cost_fake / cost_real.

## Predictions
- H1. PREDICTABLE: R < 0.1 for every S (keys for 10 tasks are cheap).
- H2. FRESH: R > 10 at S = 30 and S = 100, c_key 0.1 (the task space is far larger than the skill set).
- H3. LEAKY: R rises with P; at P = 1000, S = 30, c_key 0.1, R > 1.
- H4. At S = 12 (a small domain) even FRESH gives R < 2: small task spaces can be keyed.

## What would change the conclusion
If FRESH does not make faking cost more than real work at realistic domain sizes, the index route does not anchor
anything and P1 stays where it was.

## Honest floor
Skills-as-sets is a cartoon of knowledge; real contributions are partial, overlapping and noisy, and real answer
keys can generalize a little. It tests only the combinatorial core of "teaching to the test".
