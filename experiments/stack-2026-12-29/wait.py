"""Exploratory: the speed limit. A ring vouches to the limit, honest people don't. Which product of stake and waiting time stops a ring whose junk fools everyone (c=1)?"""
import stack
from multiprocessing import Pool
def job(a):
    w, c = a; stack.WAIT = w
    b = max((( sum(stack.run(("stake","audit","wait"), c, .1, s, k)[0] for k in range(3))/3, sum(stack.run(("stake","audit","wait"), c, .1, s, k)[3] for k in range(3))/3) for s in stack.STRATS), key=lambda x: x[0]); return a, b
if __name__ == "__main__":
    with Pool(3) as p: r = dict(p.map(job, [(w, c) for w in (1, 2, 4, 6, 8) for c in (.5, 1)], chunksize=1))
    print("wait (windows), ring's most growth per window 1/(9*wait), ring share at c=0.5, at c=1, honest total x")
    for w in (1, 2, 4, 6, 8): print(f"  {w}   {1/(9*w):5.1%}   {r[w,.5][0]:6.1%}   {r[w,1][0]:6.1%}   honest x{r[w,.5][1]:.2f}")
