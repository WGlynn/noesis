"""E4: vesting + clawback grid (deterministic). See PREREG.md; values fixed there."""
from itertools import product

A = [0, .25, .5, .75, .9, 1]
WS = [0, 1, 2, 5, 10, 20, 50, 100]
BS = [0, .25, .5, 1, 2]
WBS = [10, 50, 200]
HS = [0, .001, .005, .02, .1, .5]
CF = [0, .1, .25, .5, .75, .9]
D_POOR, D_RICH, D_RING, C_REAL = 0.05, 0.005, 0.005, 0.5


def profit(a, w, b, wb, d, hazard, cost):
    keep = (1 - d) * (1 - hazard)
    return a + (1 - a) * keep ** w + b * keep ** wb - b - cost


def designs(bonds):
    for a, w, b in product(A, WS, BS if bonds else [0]):
        for wb in (WBS if b > 0 else [0]):
            yield a, w, b, wb


def works(dsn, h, cf, e):
    a, w, b, wb = dsn
    return profit(a, w, b, wb, D_RING, h, cf) <= 0 and profit(a, w, b, wb, D_POOR, e, C_REAL) > 0


def region(bonds, e, only=None):
    out = {}
    for h, cf in product(HS, CF):
        ds = [only] if only else list(designs(bonds))
        hit = [d for d in ds if works(d, h, cf, e)]
        out[(h, cf)] = hit[0] if hit else None
    return out


def show(title, reg):
    print(title)
    print("  h\c_fake " + " ".join(f"{c:>5}" for c in CF))
    for h in HS:
        print(f"  {h:<8} " + " ".join(f"{'Y' if reg[(h, c)] else '.':>5}" for c in CF))
    print("  working cells:", sum(1 for v in reg.values() if v))


for e in (0, 0.01):
    one, two = region(False, e), region(True, e)
    show(f"\nSINGLE-TRACE (B=0), e={e}", one)
    show(f"TWO-TRACE (bonds allowed), e={e}", two)
    extra = [k for k in two if two[k] and not one[k]]
    print("  cells only bonds make work:", extra)
    for k in extra[:4]:
        print("   ", k, "example design (a, W, B, W_B):", two[k])
pay_now = region(False, 0, only=(1, 0, 0, 0))
print("\nPAY-AT-ONCE (a=1,W=0,B=0), e=0 working cells:", sum(1 for v in pay_now.values() if v))
print("H1 single-trace works at (h=.005, c=.25), e=0:", bool(region(False, 0)[(.005, .25)]))
print("H3 at h=0: single", [c for c in CF if region(False, 0)[(0, c)]], "two", [c for c in CF if region(True, 0)[(0, c)]],
      "pay-now", [c for c in CF if pay_now[(0, c)]])
print("H4 at h=.5 (two-trace, e=0):", [c for c in CF if region(True, 0)[(.5, c)]])
