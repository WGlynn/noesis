# The fake-work problem: what was tried, by whom, and what happened

An index of the joint work on telling fake mutual use from honest use, started when VovkaBtelege took on the problem on 2026-12-31. Each line is an idea, whose it
was, and what the test showed. Numbers and limits are in the linked pages. Everything here was tested in simulation or on crates.io records. None of it is built into Noesis.

Details: [D] = [`DESIGN-unscored-until-used.md`](../DESIGN-unscored-until-used.md), [R] = [`rules_on_real_accounts.md`](../../experiments/hidden-ring-2027-01-01/rules_on_real_accounts.md),
[W] = [`attacks.py`](../../experiments/work-oracle-2027-01-02/attacks.py).

| Date | Idea | Whose | What the test showed | Commit |
|---|---|---|---|---|
| 12-28 | Score work only once someone with standing depends on it | Boardy | Will made it the rule on 12-29. Alone it makes a patient ring stronger [D] | `a1f271ad` |
| 12-30 | Does that rule stop a ring? | VovkaBtelege | Necessary, not sufficient: one opening lets the ring in [D] | `c8737c54` |
| 12-31 | Signs in who used whose work | VovkaBtelege | Density catches a simple ring. 48 helper accounts hide it, and close honest teams get flagged [D] | `b2f0cb87` |
| 01-01 | A scanner that isn't told who the group is | VovkaBtelege; group search by Jarvis | The measure works on large closed groups, not on small cells [D] | `b9372acc` |
| 01-01 | Look at who let the cell in | small-cell point by VovkaBtelege; count by Jarvis | A sign, not a wall [D] | `18ff98e0` |
| 01-01 | A penalty for vouching for a fake | VovkaBtelege | Better than a cost that is simply spent. Still needs a check that catches fakes [D] | `22a9374a` |
| 01-01 | Vouchers who learn from the record | VovkaBtelege | 92% of honest newcomers and 14% of fakes accepted. More helper accounts beat it [D] | `412b366f` |
| 01-01 | Count outside users | VovkaBtelege | Not enough: anyone can be an outside user [D] | `1fc18dfa` |
| 01-01 | Weigh each use by shared neighbours and mutual use | VovkaBtelege | Stops a closed cell, not decoys [D] | `18c96786` |
| 01-01 | Ask for several users with standing | VovkaBtelege | Raises the price for the ring and for newcomers alike [D] | `c7e3c820` |
| 01-01 | A bond lost when the fake is caught | VovkaBtelege | Strengthens a good check, can't replace one [D] | `000d7e6c` |
| 01-01 | An alarm for sudden vouching | VovkaBtelege | A speed limit, not a wall [D] | `9a3d7471` |
| 01-01 | Search 400,000 random rules for ones that carry over | VovkaBtelege | With real honest accounts, all rules together fail: 24% of newcomers flagged [R] | `6183a275` |
| 01-01 | Better cut-offs, one best rule per ring kind | VovkaBtelege | Passes on real accounts: 87% of an unseen ring, 2.3% flagged [R] | `b4608463` |
| 01-01 | A ring that copies real accounts | Jarvis | Gets past those rules (19% caught) and the group search (0%) [R] | `b4608463` |
| 01-01 | Is there a sign that is expensive to copy? | VovkaBtelege | None found in users, links or age [R] | `7de45578` |
| 01-01 | Does growing expose a fake group? | VovkaBtelege | Not to his scanner at normal activity. Small cells stay harmless only with the rule in line 1 [R] | `26fb60f1` |
| 01-01 | Two single rules from a simulation with the real spread of links | VovkaBtelege | Fail on real newcomers: 16% and 11% flagged [R] | see [R] |
| 01-01 | One frozen rule list, tested on a later year | search by VovkaBtelege; selection and test by Jarvis | Passes: 2.3% of newcomers flagged, about 95% or more of each of his ring kinds. 9% of the copying ring. One free account per fake beats it, see below [R] | this page's first commit |
| 01-01 | One free, ordinary account added as a user of each fake | attack by Jarvis | Beats the frozen list: quiet ring 100% to 0% [R] | see [R] |
| 01-01 | Retrain with that trick in the training rings; calibrate four signs on real distributions | VovkaBtelege's proposal; run by Jarvis | Seven of his nine kinds stay at 85% or more even with 4 free accounts per fake. The quiet ring falls to 30 to 41%: fails the line [R] | see [R] |
| 01-01 | One calibrated cut-off per sign, checked on real newcomers | VovkaBtelege | No sign works on all kinds (best: 83% caught, 5.7% flagged). One free account per fake beats every rule it finds [R] | see [R] |
| 01-01 | Count only users with standing | Jarvis, with the signs of VovkaBtelege | Free accounts stop working. 40 free links per member still do (7% caught): fails the line [R] | see [R] |
| 01-01 | Fix in advance where standing starts | Jarvis, with the origin formula of VovkaBtelege | Free accounts and free links stop working. What is left is careless vouches: 1 leaves 73% of the quiet ring caught and 21% of the copying ring, 10 leave 11% and 5% [R] | see [R] |
| 01-01 | Catch a copy because it has a twin | VovkaBtelege | Catches exact copies. Change each number by up to 5% and it catches 3%, and it flags the person who was copied [R] | see [R] |
| 01-01 | Can any detector built only on links be perfect? | VovkaBtelege | No. A fake group can build exactly the links an honest group has, so anything that sees only links gives both the same answer. Known for reputation scores that treat all accounts alike (Cheng and Friedman 2005, *Sybilproof reputation mechanisms*). Our tests show how cheap this is, they don't prove it. Fixed starting accounts are a way out, because accounts are then not all alike [R] | see [R] |
| 01-01 | A vouch lapses unless someone independent confirms it; a slow limit on vouching | VovkaBtelege; stricter readings by Jarvis | As proposed the ring confirms itself: 0% caught once it adapts. Needing two accounts that are already in raises the price from one careless vouch to three, but lets in only 2 of 47 real newcomers. The limit slows a ring, it doesn't stop it [R] | see [R] |
| 01-01 | In right away, but small until a second person confirms | Jarvis, built on VovkaBtelege's probation and capacity | Fails on both sides: three careless vouches open everything, and at most 47% of newcomers earn from day one [R] | see [R] |
| 01-01 | A limit per account that never lifts | the method is Raph Levien's (Advogato, 2000); vouching capacity brought in by VovkaBtelege; runs by Jarvis | Caps a ring at the limit per careless account. But early arrivals use up the room: played forward for three years, 1 of 68 newcomers is paid at a limit of 10, 30 of 68 at 50 [R] | see [R] |
| 01-01 | Graduate once independent older accounts use your work | VovkaBtelege | At best 45% of last year's newcomers graduate within 60 days, he wanted over 80%. A ring passes with a handful of quiet accounts made 90 days ahead [R] | see [R] |
| 01-01 | Lock the voucher's capacity unless somebody else uses the newcomer | VovkaBtelege | Costs honest vouchers little, but one free account gives every fake the signal, and each new member brings fresh capacity. 55% of last year's newcomers give the signal within 60 days [R] | see [R] |
| 01-01 | Room that comes back every year, with a part kept for newcomers | refilling room proposed by VovkaBtelege, method by Raph Levien (2004); newcomers' part, runs and attack by Jarvis | Looked like a pass: 98% or more of newcomers with a route paid, a ring held to about 2%. Breaks when the ring picks its targets (71% in the worst year), and it needs a permanent exemption for early accounts [R] | see [R] |
| 01-01 | Undo a fake later and freeze its voucher | VovkaBtelege; wider versions, runs and attacks by Jarvis | His rule harms no honest account but leaves 81% of a ring when one fake in ten is found. Going further up cuts the ring and takes 12 to 21 honest accounts with it. The best version found (9% left, 1 honest account) leaves 89% once two people vouch carelessly [R] | see [R] |
| 01-01 | Signs in the work: release history, version jumps, dependency mix | VovkaBtelege; runs by Jarvis | Can't catch a copy of a real record. Three or more signs flag 7% of real newcomers (25% on their first day), and two lines of text get a fake below that [R] | see [R] |
| 01-01 | Independent Ancestor Rule: wait for an account 180 days old from another branch | VovkaBtelege; runs by Jarvis | 21% of last year's 47 newcomers get through within 90 days. Loose reading: one free old account opens it. Strict reading: three slips, or two if accounts on hold can vouch, and 6% get through. Mostly a delay: 15 of 29 have any second user after 90 days [R] | see [R] |
| 01-01 | Judge the work: is its text new, and does somebody outside need it | Jarvis, after VovkaBtelege's point that vouching stays a social risk | Newness of the text fails: copies get outside users as often as originals (7.3% against 6.2%), many are useful forks, and rewording hides a copy. A clue that holds: copies of a package people used that had been silent for a year get users 2 to 3 times as often. It shows where work is needed, not who is honest [R] | see [R] |
| 01-02 | A careless voucher loses half of what they put behind that vouch | ruled by Will, on VovkaBtelege's bond; arithmetic by Jarvis | With 9 put up per 1 gained, fakes stop paying at 18% caught (10% if all is lost). Holds after one careless vouch, not after ten. Breaks if one amount may stand behind many vouches [D] | see [D] |
| 01-02 | Judge the work, not the person: run it on hidden tests drawn after it is locked in, and pay for the state it reaches, not for the event of a fix | VovkaBtelege; attacks by Jarvis | Stops memorised tests and a fix made only for the reported case. Beaten three ways: break it and fix it again (ten rounds pay 6.5 times, paying only above the best version so far stops that), write for the public test maker (100% on hidden tests, 0% on larger inputs), and pass without doing the job (a packer that never packs). It shows that work runs right, not that anybody needs it. Toy tasks only [W] | see [W] |

**Still open:** how to make a careless vouch rare or expensive, how to cap it without shutting out the people who come later, whether the account that lets someone in is really someone else, how to find a fake afterwards without hitting honest people, and how much of the need for a piece of work can be read from the record without anybody's word.

His programs were sent privately, so they aren't posted here. The ideas, tests and corrections are credited to him as above.
