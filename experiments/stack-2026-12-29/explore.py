"""After the pre-registered run (exploratory, chosen after seeing it): drop the thread, and ask for 4 of 5 votes to condemn.
Run: python explore.py verdict | python explore.py guess"""
import sys
from multiprocessing import Pool
from stack import cell
SAW, ALL, C = ("stake", "audit", "wait"), ("stake", "audit", "wait", "thread"), (0, .25, .5, .75, 1)
def show(rows, C, seeds=3):
    jobs = [(l, c, r, seeds, dict(k)) for _, l, r, k in rows for c in C]
    with Pool(6) as p: res = p.map(cell, jobs, chunksize=1)
    print(f"{'':50s}" + "".join(f"c={c:<7}" for c in C) + "honest loss at c=0, 0.5")
    for i, (name, *_ ) in enumerate(rows):
        b = [x[1] for x in res[i * len(C):(i + 1) * len(C)]]; print(f"{name:50s}" + "".join(f"{x[0][0]:<9.1%}" for x in b) + f"{b[0][0][1]:.1%}, {b[C.index(.5)][0][1]:.1%}")
if __name__ == "__main__":
    if sys.argv[1] == "verdict":
        show([(f"{n}, {b} of 5 to condemn, ring starts at {r:.0%}", l, r, (("bar", b),)) for n, l in (("no thread", SAW), ("thread", ALL)) for b in (3, 4) for r in (.1, .25)] + [("no thread, 3 of 5, ring starts at 2%", SAW, .02, ()), ("no thread, 4 of 5, ring starts at 40%", SAW, .4, (("bar", 4),))], C)
    else:
        show([(f"no thread, ring 10%, honest spot {s:.0%}, {a:.0%} checked", SAW, .1, (("spot", s), ("audit", a))) for s in (.6, .8) for a in (.06, .12, .25)] + [(f"no thread, ring 10%, false alarms {f:.0%}", SAW, .1, (("false", f),)) for f in (.01, .15)], C)
