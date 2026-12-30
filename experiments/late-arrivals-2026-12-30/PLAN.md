# Is today's score fair to people who arrive late? Plan, written before opening the data

Written 2026-12-30, 08:5x CT. The archive has not been downloaded yet, so nothing below was chosen after seeing it.

## Why
Will's proposed first stop condition: the score is fair to people who arrive late, shown on writing by many authors. The
earlier test used three texts, each from one project. In its last tenth of posts, 61%, 71% and 85% scored zero.

## Data
opensource.stackexchange.com.7z, 16.9 MB, from archive.org/download/stackexchange (dated 2024-04-06). Uploaded by Stack
Exchange, CC BY-SA 4.0. Questions and answers by many people, each with a date and an author number. One site, one topic
(open source licensing), in English. Text stays on this PC; only counts get reported.

## Method
- Every question and answer, oldest first. HTML tags removed. One post is one contribution. Author is the numeric id.
- Score: the rule the reference node runs today, called from the noesis crate, similarity floor 62259 of 65536 (95%).
- Main measure, the same-post test: take 300 posts at random (fixed seed) and score each one as if it arrived after the
  first 1%, 10%, 50% and 100% of the other posts. The post does not change, only when it arrives. That separates lateness
  from quality.
- Also: share of posts that score zero in each tenth; score per 1,000 characters in each tenth; share of all standing held by
  people whose first post is in the first tenth against the last tenth, per post written.
- Votes on the site are shown as a side note only. Older posts had more time to collect them, so they can't settle anything.

## What counts as passing, fixed now
- PASS: the typical (median) post scores at least 80% as much arriving last as it would arriving after the first tenth.
- FAIL: under 50%, or more than a quarter of the posts in the last tenth score zero.
- Between: unclear, say so.

## What I expect
FAIL, and badly: the median post arriving last keeps under 10% of what it would score after the first tenth, and more than
half of the last tenth score zero. English runs out of new four-letter pieces. Many authors on one topic should help little.
What would surprise me: more than a third kept.

## Follow-up, only exploratory
The same test with pieces of five words, to see if a bigger piece fixes lateness. Whatever it shows is a lead, not a
result: a bigger piece may be easier to cheat, and that is not tested here.

## What this can't show
One site on one topic. It says nothing about fake work, and nothing about whether a score is deserved.

---
# Addendum, written after the first result and before this second test (2026-12-30, 08:55 CT)

First result: FAIL. 96.6% of the last tenth scored zero. Five-word pieces kept 93% of the typical post's score, but that is
exploratory, and it may only mean the rule turned into paying by length.

Second test, exploratory. For pieces of 4, 6, 8, 12 bytes and 1, 2, 3, 5 words, with the 95% floor unchanged and the whole
site already posted, measure four things against what an honest new post earns:
1. Late: what a typical post keeps arriving last instead of after the first tenth.
2. Copy: an existing post with one word in five swapped for a random other word from the site. Also one in ten.
3. Salad: the same number of random words from the site, in random order.
4. Letters: random letters, same length.
Prediction: no size passes both ways. Sizes that are fair to late posts pay a lightly changed copy at least half of what an
honest post gets, and salad earns at least as much as honest writing at every size.

---
# Second addendum, written before the third test (2026-12-30, 09:05 CT)

Second result: my main prediction held, one part was wrong. No piece size passes both ways. Five words is the only size fair to late
posts, and there a copy with one word in five swapped earns 116% of an honest post. Wrong: at 4 bytes and at 1 word, random
words earn nothing (random letters earn hundreds of times an honest post).

Third test, exploratory. The rule now compares a new post with everything ever posted, taken together, and that pile fills up. Compare it with
each earlier post on its own instead: refuse a post if one single earlier post holds more than T of its 4-byte pieces.
Pay for five-word pieces that nobody has posted before.
T is picked on the older half of the site only: the value that wrongly refuses 1% of honest posts there. Then it is used unchanged on the newer half.
- Late test: same post placed after the first tenth and at the end.
- Fakes, made from earlier posts: one word in ten swapped, one in five swapped, two posts stitched together, three stitched with one word in
  five swapped, random words, random letters.
GOOD enough to keep looking: late posts keep 80%, honest posts wrongly refused under 5%, both lightly changed copies under 10% of honest pay.
Prediction: it passes those. It fails on stitched-and-swapped copies, random words and random letters, which still earn about as much as
honest writing. So it could fix lateness. It can't fix fake work.
