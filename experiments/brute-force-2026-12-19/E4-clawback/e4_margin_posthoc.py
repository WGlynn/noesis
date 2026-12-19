"""POST-HOC (not pre-registered): E4 working regions when the poor honest contributor must keep margin m."""
import e4_sim as s
from itertools import product
for m in (0.0, 0.05, 0.1, 0.2):
    for bonds in (False, True):
        cells = []
        for h, cf in product(s.HS, s.CF):
            if any(s.profit(*d, s.D_RING, h, cf) <= 0 and s.profit(*d, s.D_POOR, 0, s.C_REAL) > m for d in s.designs(bonds)):
                cells.append((h, cf))
        low_h = [c for c in cells if c[0] <= 0.005]
        print(f"margin>{m:<4} {'two-trace' if bonds else 'single':9} cells={len(cells):2}  low-h (wash) cells={low_h}")
