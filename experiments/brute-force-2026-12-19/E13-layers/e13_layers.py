"""E13: does the cost of faking multiply across layers, or add? (October's open test 2). Deterministic.

Two kinds of layer. PRICED: passing costs the ring c per unit (money, energy, time); a real contributor passes for
about nothing because its independence is real. DETECTING: a fake is caught with probability p and its entry cost is
lost. Shared asset: one bundle (an old account with money and history) passes k layers at once.
"""
from itertools import product

C, P = 1.0, 0.5   # cost per priced layer; catch probability per detecting layer


def priced(n, shared_k=0, bundle_cost=C):
    """Cost to pass n priced layers when one bundle passes shared_k of them."""
    return (bundle_cost if shared_k else 0) + (n - shared_k) * C


def detecting(n, entry=C, rho=0.0):
    """Expected cost per fake that gets through n detecting layers. rho = correlation of their blind spots:
    with probability rho the layers share one draw (caught by all or none), else independent."""
    survive_indep = (1 - P) ** n
    survive_shared = 1 - P
    survive = rho * survive_shared + (1 - rho) * survive_indep
    return entry / survive


print("layers  priced(separate)  priced(one asset passes 2)  detecting(indep)  detecting(rho=0.5)  detecting(rho=1)")
for n in (1, 2, 3):
    print(f"{n:<7} {priced(n):<17.2f} {priced(n, shared_k=min(2, n)):<27.2f} {detecting(n):<17.2f} "
          f"{detecting(n, rho=0.5):<19.2f} {detecting(n, rho=1.0):.2f}")
