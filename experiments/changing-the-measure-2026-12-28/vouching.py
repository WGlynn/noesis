"""Can a ring grow its standing if every vouch puts the voucher's own standing at risk?

Boardy's rule (2026-12-28): a voucher puts standing behind each claim, can't risk more than it holds, and each further
vouch in the same window costs more. Compared with a flat ratio: always risk X standing per 1 vouched for.

Unit: 1 = what one post earns. A window ends with each vouch either caught (the post earns nothing and the voucher
loses what it risked) or not (the post earns 1 and the risked standing is free again). Nothing here is built.
Run: python vouching.py
"""
import random

def windows_to(target, rule, quiet, caught=0.0, start=16, seed=1, limit=400):
    """Windows until the ring's total reaches target, and the most vouches any one account made in a window."""
    rng = random.Random(seed)
    acc = [1.0] * start if quiet else [start / 2, start / 2]
    fan = 0
    for w in range(1, limit + 1):
        new, gain = [], [0.0] * len(acc)
        for i, s in enumerate(acc):
            n, risked = 0, 0.0
            while True:
                price = rule(n + 1)
                if risked + price > s + 1e-9 or (quiet and n >= 1 and rule(2) > rule(1)):
                    break  # out of standing, or (quiet) stop before the price rises
                n += 1
                risked += price
                if rng.random() < caught:
                    gain[i] -= price
                elif quiet:
                    new.append(1.0)          # the post belongs to a fresh account
                else:
                    gain[1 - i] += 1.0       # two accounts vouch for each other
            fan = max(fan, n)
        acc = [s + g for s, g in zip(acc, gain) if s + g > 1e-9] + new
        total = sum(acc)
        if total >= target:
            return w, fan
        if total < 1 or len(acc) < (1 if quiet else 2):
            return None, fan
    return None, fan

rising = lambda n: float(n)
print("Nobody gets caught. Windows for a ring to grow from 16 to 16,000, and the most vouches by one account in a window")
for name, quiet in (("two accounts vouching for each other (loud)", False), ("a fresh account per post (quiet)", True)):
    print(f"  rising price, {name:46s} {windows_to(16000, rising, quiet)}")

print("\nGrowth per window if everyone vouches to the limit and a share q is caught: 1 + (1-q)/X - q")
print("  X = standing risked per 1 vouched for. Break-even q = 1/(1+X)")
for X in (1, 4, 9, 19):
    print(f"  X={X:2d}: a ring shrinks only if more than {1/(1+X):.0%} is caught; all new standing is capped at {1/X:.0%} of what exists, per window")

print("\nSimulated check of the break-even at X=1 (first vouch, quiet ring, 40 windows max, 200 runs)")
for q in (0.3, 0.45, 0.55, 0.7):
    won = sum(windows_to(2000, rising, True, caught=q, seed=s, limit=40)[0] is not None for s in range(200))
    print(f"  {q:.0%} caught: ring reached 2,000 in {won} of 200 runs")
