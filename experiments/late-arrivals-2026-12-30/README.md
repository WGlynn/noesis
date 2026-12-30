# Is today's score fair to people who arrive late? No.

2026-12-30. The plan and the pass lines were written before the data was opened (`PLAN.md`). Two skeptic agents then
attacked the result. The headline held; several sentences did not and are corrected here.

## In short
On 11,645 posts by 4,086 people on one English site about one subject, the score the reference node uses today pays nothing for 96.6% of the last
tenth of posts. Most of the same posts would have scored if they had come first. And the node's submit door would refuse 99% of them before scoring.

## Data
Questions and answers on opensource.stackexchange.com, 2015-06-23 to 2024-03-31, oldest first, 13.5 MB of text. Stack Exchange, CC BY-SA 4.0. The
text is not kept here, only counts. The archive has each post as last edited, placed on the day it was first posted.

## Test 1, the planned one: FAIL
| Tenth of posts, by date | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Score zero, % | 61.7 | 88.1 | 91.4 | 93.4 | 96.3 | 95.0 | 95.6 | 97.3 | 95.3 | 96.6 |
| Refused at the submit door, % | 90.6 | 97.9 | 97.4 | 99.0 | 99.0 | 98.5 | 98.9 | 99.3 | 99.2 | 99.4 |

- The fail line was more than 25% zeros in the last tenth.
- The planned main measure broke: after the first tenth the typical post already scores zero, so there was nothing to keep.
- It is arriving late, not writing worse. The same 300 posts score zero 3.0% of the time after the first 1% of the site and 97.7% at the end. With the
  dates shuffled, the table has the same shape (56.6% to 98.3%).
- It starts early: half of new posts score zero after about 300 posts (0.3 MB of text), almost nine in ten after about 1,000 to 1,250.
- **The door** (`node/src/screen.rs`, run by `POST /submit`) refuses a post when over 80% of its pieces were seen before. It lets in 242 of the 11,645,
  and refuses 46 of the first 100. It tells the author the post is a near copy. It is one node's own filter, not a consensus rule.
- The 200 people who came in the first tenth wrote 38% of the text and hold 49% of all standing. With the dates shuffled they would hold about a quarter.
- The node's own code gives both rows (`late.rs`, `door.rs`).

## Why
The score compares a post with everything ever written, taken together. Common four-letter pieces of English are used up fast. In the last tenth, 23% of
posts have nothing new. Another 74% have a little that is new, typically 4 pieces, and the 95% similarity floor turns that into zero. Taking the
floor away does not fix it: the typical post would keep 15% of what it earned after the first tenth.

## It carries into "unscored until used"
- `value_v5` to `value_v8` multiply a post's own score by its use, so use can lower a score and never lift a zero. The draft of "unscored until used"
  adds up this same score. So a late post stays at zero however much it is used.
- Of 453 people who first posted in the last tenth, 32 have any post above zero. The rest could never become holders.
- **It shuts out honest people, not cheats.** About 30 random characters at the end lift the typical zero post above zero. Capital letters always did.

## Tests 2 and 3, exploratory: is there an easy fix?
| What a post is paid for | A late post keeps (typical) | Every fifth word swapped, against honest pay | Random words | Random letters |
|---|---|---|---|---|
| New 4-byte pieces, 95% floor (today) | 0% | 0% | 0% | about 400 times |
| New 8-byte pieces | 37% | 129% | 310% | 10 times |
| New three-word pieces | 63% | 118% | 215% | 1.9 times |
| New five-word pieces | 93% | 116% | 121% | 0.98 times |

- Five-word pieces fix lateness and pay these fakes about as much as honest writing (58% for a copy with every tenth word swapped).
- Adding a second check, refuse a post when ONE earlier post holds more than 82.8% of its 4-byte pieces, catches only the laziest copy. With every tenth
  word swapped it earns 3% of honest pay, with every eighth 34%, with every seventh 70%, with every fifth 116%.
- Paying only for what the closest single earlier post lacks keeps 81% (a skeptic's idea, not tested against fakes).
- That check has a cost: the on-chain index stores which pieces were seen, not in which post, so a script could not run it as designed.

## What it means
- The first proposed stop condition (fair to late arrivals) is not met. Nothing about the score should be locked.
- "Unscored until used" can't be built on this score as it is. The amount has to come from somewhere else: other pieces, or use itself.
- Changing the score alone won't help late authors while the door stays as it is.
- Counting text does not separate honest writing from fakes in any version tried here. That stays the open problem.

## Limits
One site, one subject, English. More subjects would slow this and not stop it, since all subjects share one pile: 10 MB of other English text alone put
81% of this site's posts at zero (a rough check on local files). Fakes were made by swapping in random words; a person or a model would do better.

## What the skeptics changed
978 times became about 400 (the first figure rested on 7 posts). "Can't become a holder" became 32 of 453. "Compare post by post" is not what fixed lateness;
the five-word pieces did. The door was missing. The 49% had no baseline. "The pile fills up" named the wrong cause for most zeros. An example with 50 made-up
users is dropped: it only worked because their posts were random bytes. The clock times I wrote in the two addenda of `PLAN.md` are wrong (they say 08:55 and
09:05). File times confirm that the plan came before the download and the second addendum before the third test. They can't show the order for the first
addendum and the second test.

## Rerun
`late.py`, `sizes.py`, `single.py`, `dump.py` on `Posts.xml`, then `late.rs` and `door.rs` against the `noesis` crate. Raw outputs are the `.txt` files. Archive: opensource.stackexchange.com.7z from
archive.org/download/stackexchange, sha256 5239d1181ccaa2e0b66edd1e28e9dde523cbb58da5c3b8fe46f2a9115bae6fc2.
