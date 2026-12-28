"""Two small sums used in docs/research/changing-the-measure-2026-12-28.md. Run: python hearing_counts.py"""
Z = 1.96  # 95%
for share in (0.10, 0.01):  # true share of unfunded claims that would hold up
    n = Z**2 * (1 - share) / (share * 0.5**2)  # hearings so the estimate lands within half of the true share
    print(f"share {share:.0%}: about {n:,.0f} hearings to land within half of the true share, 95% of the time")
print(f"100 useless proposals, each with a 1% chance to pass by luck: {1 - 0.99**100:.0%} chance at least one passes")
