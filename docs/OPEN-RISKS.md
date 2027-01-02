# Open risks that are not about the maths

Raised by VovkaBtelege on 2027-01-02, who asked that they be written down like any other known gap. None of them is closed.
Risks in the mechanism itself (fake work, late arrivals, money in the appeal court) are in the Limits section of the
[paper draft](noesis-paper-draft.pdf).

## 1. Developers may not want it

**Today:** nobody outside the project uses it, so we don't know. One thing already works the way a developer would fear: the
node's own submission filter, which is not a consensus rule, would refuse 99% of honest late posts in our test
([late arrivals](../experiments/late-arrivals-2026-12-30/README.md)). That is a gate, and it has to change before the system opens.

**What helps:** the score is public arithmetic that anyone can run again, the protocol doesn't watch people, and a fork that
carries the record keeps everybody's credit ([SECURITY.md, section 5](../SECURITY.md)).

**What would show we are wrong:** real projects look at a record of who their work is built on and don't want it, even free and
with no chain attached.

## 2. Work built to attack its judge

**Today:** no learning model scores anything. The score is integer arithmetic, so there is nothing to talk into a wrong answer.
It can still be gamed in ordinary ways. The risk begins if a learning judge is plugged in, which is a sketch, not built.

It is really three risks:

- **Escape.** Code under test breaks out of its box. This is an ordinary sandbox problem: no network, nothing to write to, hard
  limits on time and memory. A container is not a perfect wall.
- **Poisoning.** If the judge learns from what it judges, a group can teach it that junk is good
  ([noted in July, section 5b](DESIGN-authorityless-contribution-value.md)). So the work being judged must never train its judge.
- **Fooling.** A judge that stays fixed and public can be practised against offline until something slips through. Keeping it
  secret means trusting whoever holds it. **We have no answer to this one.**

**What limits the damage in the design:** the model stays outside consensus. What it says is a claim that others can dispute, never a
fact the chain computes ([where a model may sit](ADR-value-layer-placement.md)). Where a fixed test can judge the work, use that and
no model.

**What would show we are wrong:** one piece of junk, built with full knowledge of the judge, that it scores like real work and that
nobody can successfully dispute.

## 3. Nobody is in charge of security

**Today:** no outside party has audited the code or the proofs, and there is no bounty. Two small things are checked by machine: in a
simplified model of the token rules, a valid transaction neither creates nor destroys value, and a spent coin can't be spent again
([Isabelle proof](../internal/fv/README.md), run again on 2027-01-02, passed). That model is not the code, and it leaves out contribution
scores, finality, signatures and minting. The code's token rules are also tested with random inputs
([`fv_invariants.rs`](../node/tests/fv_invariants.rs)). Flaws have been found by people running attacks: an outside simulation led to
the missing check on parent links (`c6bcda9f`).

**Undecided:** a paid security council. A fixed group with power has to be watched too. Paying anyone who shows a working attack is
the other option. Neither is chosen.

**What would show we are wrong:** a flaw that was visible in the public code and was used before anyone reported it.

## 4. More questions than answers

True. This page exists so they can be counted. A risk leaves it only when a test or a ruling closes it, with a link.
