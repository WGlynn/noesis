"""Boardy's third rule (2026-12-28): a vouch is free signed evidence, and the 9 is posted only if someone contests it.

Compares a stake set aside before the vouch counts with one posted only on a contest. Sums, not a model of people.
Unit: 1 = what one post earns. Nothing here is built. Run: python contested_vouch.py
"""
X = 9

print("1. One ring account holding 9 vouches for K junk posts in a window, and a share q is contested and ruled junk")
print("   net standing after the window: gain (1-q)K, loss 9 per caught vouch but never more than the 9 it holds")
for q in (0.17, 0.5, 0.9):
    row = [f"K={K}: {(1 - q) * K - min(X * q * K, X):+.1f}" for K in (1, 10, 100)]
    print(f"   {q:.0%} caught   " + "   ".join(row))
print("   If 9 is set aside per vouch, K is 1 for this account: " +
      ", ".join(f"{q:.0%} caught {(1 - q) - X * q:+.2f}" for q in (0.05, 0.10, 0.17, 0.5)))

print("\n2. Same ratio, but the claimant sets the 9 aside instead of the voucher (users sign for free). Growth per window 1 + (1-q)/9 - q")
for q in (0, 0.05, 0.10, 0.17):
    print(f"   {q:.0%} caught: x{1 + (1 - q) / X - q:.3f}")

print("\n3. Drawn auditors split the loser's 9 five ways. What one auditor makes per audit, by share of audited vouches that are junk")
for j in (0.3, 0.1, 0.01):
    print(f"   {j:.0%} junk: paid only when the vouch loses: honest panel {X * j / 5:.3f}, panel that always says junk {X / 5:.3f}")
