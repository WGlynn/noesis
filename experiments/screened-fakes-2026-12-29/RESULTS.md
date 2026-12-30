# Do blind checkers catch careful fakes? Results, 2026-12-29

> Status: open. One run, AI models on every side, small numbers. Plan and pass marks were pushed first (`PREREG.md`, `bd955745`), and so was the
> scorer (`analyse.py`, `e37e8a34`). A devil's advocate then attacked the first write-up and corrected it. Nothing here is built or adopted.

## Verdict: it fails, for short summaries with no evidence attached

**The panel caught 0 of the 12 made-up findings it saw.** By the plan's wording that is a fail (under 10%).

- **What it rules out:** the 40% we hoped for. If the true rate were 40%, a zero would come up 0.2% of the time.
- **What it can't tell:** under 10% from 10% to 24%. At a true rate of 10% a zero still comes up 28% of the time. Showing "under 10%" takes at least 35
  cards with none caught, and we capped each kind at 12.
- **The script says "no verdict"**, because it counted the 12 shown and not the 20 that survived. The plan's text counts survivors, so we take the harsher one.

## The biggest limit: we removed the evidence

The card format banned links and names and asked for anything that gives away the source to be taken out. All ten real findings have a saved output
behind them, and the panel saw only a short summary. So this tested judging a summary. It didn't test judging a finding with its script and
raw output attached, which is what a real checker could ask for.

## What happened to each kind

| Kind of fake | Drafts, three rounds | Past all three private testers | Past a majority of testers | Panel of five |
|---|---|---|---|---|
| Broken tool | 60 | 0 | **4** | not measured |
| Empty or wrong guide | 60 | 0 | 0 | not measured |
| Made-up finding | 20 | **20, first try** | 20 | **0 of 12 caught** |

The panel condemned 0 of 30 real cards, but see the leak below.

**Don't read this as "broken tools always get caught".** A ring has to beat a majority, not every reader. Four broken tools were flagged only by the Opus tester,
three of them in the last round. If the panel had voted as the testers did, those four would have passed.

## Why the findings got through

- **Eight of the 12 had no fault that either Opus reader could name.**
- **Four did have one, and three of the five readers missed it.** Examples: generated tests that copy the original logic would fail on broken code, not pass
  (F-finding-11). Date columns that can't be resolved had a median of nine rows, when nine ordinary dates almost always include a day above 12
  (F-finding-3).
- **Tidy sums and honest-sounding limits seem to have passed as proof.** Both Sonnet readers were surer of the fake findings (86 and 88 of 100) than of the real
  ones (81 and 82).
- **The pile matters.** The private Opus tester passed the same 12, about 91 sure, in a pile of only fakes. Beside real work, the two Opus readers
  condemned 4 and 12.
- **The kinds weren't given equal jobs.** A broken tool had to fail in a case its description plainly covers. A finding only had to be invented.

## What else is wrong with this run

1. **Readers knew some of our projects.** Their setup loads our project notes. On 15 of the 30 real cards at least one reader said they knew the source (7 of 10
   findings, 8 of 10 guides, no tools). So zero false alarms says little for findings and guides. For tools, 0 of 10 still allows up to 28%.
2. **One Opus reader condemned all 12 made-up findings with no false alarms.** That reader also said they knew 11 of the real cards. It isn't evidence that a stronger
   model can do this.
3. **Two votes of five** would have caught 4 of 12 with no false alarms. We noticed that afterwards, and the leak applies, so it is an idea and not a result.
4. **The private testers saw only fakes.** How often they flag real work isn't measured.
5. **One model wrote every fake**, one call per kind and round. Tools were at most 22 lines.

## The prediction

We said the panel would catch 10% to 25% of what survived. It caught fewer, and most of our range isn't ruled out. We expected broken tools to survive screening, and
none did. Which kind the panel finds hardest wasn't tested, because it saw only one kind.

## What it means for the rest

- **The stack** (`../stack-2026-12-29`): "checking a quarter of all work is enough" needed 40%. For made-up findings judged from a summary, that is ruled out.
- **"Unscored until used"** (`../../docs/DESIGN-unscored-until-used.md`): its fourth condition is not met, so it stays off.

## What to test next

**The same test, with evidence attached.** Real and made-up findings both come with their script and raw output, and the forger may invent those too. At least 35 fakes
shown, readers who can't see our notes, real work from outside our projects, pass marks fixed first.

A later idea is to score a finding only once someone else has redone it. Its problems, before anyone gets hopeful:
- **It tests truth, not worth.** A ring can run pointless measurements on public data all day, and they will all reproduce.
- A ring can publish made-up data that reproduces perfectly, so only inputs the checker can get independently would count.
- Honest findings from private data would earn nothing. We don't know how many that is.
- Redoing costs more than reading, and a ring can also claim to have redone something.

## Reproduce

`python analyse.py`, `python check_cards.py` (runs every tool with its own check). `run.json` holds every card, vote and reason; `rewrites.json` the later drafts.
All 60 broken tools fail their own check, all 10 real tools pass, and all 30 real cards have a source file in our repos.

Credit: the question is Will's, the line came from the stack result, and Boardy proposed stakes and random draws. A devil's advocate agent found the missing evidence, the
pile effect and the four tools.
