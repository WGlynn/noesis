"""Boardy's second rule (2026-12-28): draw the voucher at random, pay for the answer, and kill the account on a proven bad vouch.

Sums, not a model of people. Draws are weighted by standing, so a share s of standing is a share s of draws.
Run: python random_draw.py
"""
from math import comb

def majority(p, n):
    """Chance that more than half of n independent draws go one way, if each does with chance p."""
    return sum(comb(n, k) * p**k * (1 - p) ** (n - k) for k in range(n // 2 + 1, n + 1))

print("1. Chance a junk claim passes, by the share of draws that say 'not junk' whatever they see (bought, in the ring, or not looking)")
for n in (1, 5, 15):
    print(f"   {n:2d} draws: " + ", ".join(f"{s:.0%} -> {majority(s, n):.1%}" for s in (0.1, 0.3, 0.5)))

print("\n2. One strike for being wrong: chance an honest drawee still has an account, by how often they misjudge")
for e in (0.01, 0.05):
    print(f"   wrong {e:.0%} of the time: " + ", ".join(f"after {k} answers {(1-e)**k:.0%}" for k in (20, 100, 200)))

print("\n3. Keep vouching by use at 9 to 1, and use the random draw to audit some vouches. Share of vouches to audit so a junk ring shrinks (more than 10% caught)")
for bad, acc in ((0.1, 0.9), (0.3, 0.9), (0.1, 0.6), (0.3, 0.6)):
    caught = majority((1 - bad) * acc, 5)
    need = 0.1 / caught
    print(f"   {bad:.0%} of draws bad, honest drawees spot junk {acc:.0%} of the time, 5 draws: an audit catches {caught:.0%}, so audit {'more than ' + format(need, '.0%') if need < 1 else 'can never be enough'}")

print("\n4. What an honest voucher loses on average per vouch at 9 to 1, if drawees are wrong about good work as often as about junk (no bad draws)")
for acc, audit in ((0.9, 0.12), (0.6, 0.17)):
    print(f"   right {acc:.0%} of the time, {audit:.0%} audited: {9 * audit * majority(1 - acc, 5):.3f} standing lost, and nothing gained when the vouch is good")
