"""E8: cost to fake a transfer test vs cost of real skills (deterministic). Values fixed in PREREG.md."""
from math import comb, ceil

T, K, TARGET = 20, 3, 0.5
print("S    N_tasks  real_m  setting          c_key  fake_cost  R=fake/real")
for S in (12, 30, 100):
    n = comb(S, K)
    m = next(m for m in range(K, S + 1) if comb(m, K) / n >= TARGET)
    for c in (0.01, 0.1):
        rows = [("PREDICTABLE", ceil(TARGET * T) * c)]
        rows += [(f"LEAKY P={P}", ceil(TARGET * min(P, n)) * c) for P in (40, 200, 1000)]
        rows += [("FRESH", ceil(TARGET * n) * c)]
        for name, fake in rows:
            print(f"{S:<4} {n:<8} {m:<7} {name:16} {c:<6} {fake:<10.2f} {fake / m:.3f}")
