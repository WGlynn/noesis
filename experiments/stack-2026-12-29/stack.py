"""Do Noesis's partial defenses add up? See PREREG.md. A toy model; nothing here is built.
Run: python stack.py            (about a minute, 6 processes)"""
import itertools, random, sys
from multiprocessing import Pool

T, GROW, X, AUDIT, WAIT, SPOT, FALSE, ODD, ODDP, JURY = 80, .02, 9, .12, 4, .8, .05, .02, .6, 5

def run(layers, c, r0, strat, seed, spot=SPOT, false=FALSE, audit=AUDIT, bar=3):
    stake, audits, wait, thread = (k in layers for k in ("stake", "audit", "wait", "thread"))
    spend, size, split = strat                       # share of standing used per window, size of each junk work, standing per ring account
    rng = random.Random(seed); W = WAIT if wait else 1
    free, ring, made, backed = [], [], [], []        # per account: unlocked standing, is ring, works authored, works vouched for
    def account(is_ring, s=0.):
        free.append(s); ring.append(is_ring); made.append([]); backed.append([]); return len(free) - 1
    for _ in range(300): account(False, rng.expovariate(.3))
    H = sum(free); R = H * r0 / (1 - r0)
    honest = list(range(len(free))); crew = [account(True, R / max(1, round(R / split))) for _ in range(max(1, round(R / split)))]
    works, pending = [], []                          # work: [size, ring?, fools everyone?, author, [(account, locked)], due, state]  state 0 waiting 1 counted 2 junk
    locked = {False: 0., True: 0.}; earned = {False: 0., True: 0.}; lost = 0.; panels = 0
    total = lambda side: sum(f for f, k in zip(free, ring) if k == side) + locked[side]
    def judge(w, share):
        nonlocal panels
        panels += 1; bad = 0; odd = w[2]
        for _ in range(JURY):
            if rng.random() < share: bad += not w[1]                                   # ring members clear their own and condemn others
            else: bad += rng.random() < ((0 if odd else spot) if w[1] else (ODDP if odd else false))
        return bad >= bar
    def add(side, v, author, backers, t):
        w = [v, side, rng.random() < (c if side else ODD), author, backers, t + W, 0]; works.append(w); pending.append(w); made[author].append(w)
        for a, amt in backers: free[a] -= amt; locked[side] += amt; backed[a].append(w)
        return w
    for t in range(T):
        still = []
        for w in pending:
            if w[6] == 2: continue
            if w[5] > t: still.append(w); continue
            w[6] = 1; free[w[3]] += w[0]; earned[w[1]] += w[0]
            for a, amt in w[4]: free[a] += amt; locked[w[1]] -= amt
        pending[:] = still
        h, r = total(False), total(True); share = r / (h + r) if h + r else 0
        if share > .9: break                                                           # the ring has won; stop early
        new, want = [], GROW * h
        weights = [max(0., free[a]) for a in honest]; order = rng.choices(honest, weights=weights, k=4000) if sum(weights) > 0 else []; i = 0
        while want > 0 and i < len(order) - 40:
            v = rng.expovariate(1); need = X * v if stake else 0; got = []; names = set()
            while (need > 1e-9 or len(got) < 3) and i < len(order):
                a = order[i]; i += 1
                if a in names: continue
                names.add(a); amt = min(need, free[a] * .5) if stake else 0; need -= amt; got.append((a, amt))
            if need > 1e-9: break
            author = rng.choice(honest) if rng.random() < .6 else account(False)
            if author == len(free) - 1 and not made[author] and free[author] == 0: honest.append(author)
            new.append(add(False, v, author, got, t)); want -= v
        budget = spend * sum(free[a] for a in crew if free[a] > 0)
        pool = sorted((a for a in crew if free[a] > 1e-6), key=lambda a: -free[a]); j = 0
        while pool and budget > 1e-6 and len(new) < 6000:
            cost = X if stake else 1; v = min(size, budget / cost); need = cost * v; got = []
            if v < .02: break
            while need > 1e-9 and j < len(pool):
                a = pool[j]; amt = min(need, free[a]); need -= amt
                if amt > 1e-9: got.append((a, amt if stake else 0))
                if stake or need > 1e-9: j += 1
                if not stake and need <= 1e-9: j += 1
            if need > 1e-9: break
            kid = account(True); crew.append(kid); new.append(add(True, v, kid, got, t)); budget -= cost * v
        if audits:
            queue = [w for w in new if rng.random() < 1 - (1 - audit) ** w[0]]; seen = set(map(id, queue))
            while queue:
                w = queue.pop()
                if w[6] or not judge(w, share): continue
                w[6] = 2; locked[w[1]] -= sum(a for _, a in w[4])
                if not w[1]: lost += w[0] + sum(a for _, a in w[4])
                if thread:
                    near = [x for a, _ in w[4] for x in backed[a] + made[a]] + backed[w[3]] + made[w[3]]
                    for x in near:
                        if x[6] == 0 and id(x) not in seen: seen.add(id(x)); queue.append(x)
    h, r = total(False), total(True)
    return r / (h + r), lost / max(1e-9, earned[False]), panels / max(1, len(works)), h / H

STRATS = list(itertools.product((1., .25), (1., 6.), (9., 60.)))
def cell(job):
    layers, c, r0, seeds, kw = job; best = None
    for s in STRATS:
        runs = [run(layers, c, r0, s, k, **kw) for k in range(seeds)]; m = [sum(x) / seeds for x in zip(*runs)]
        if best is None or m[0] > best[0][0]: best = (m, s, max(x[0] for x in runs))
    return job, best

if __name__ == "__main__":
    A = {"use only": (), "+ stake": ("stake",), "+ audit": ("audit",), "+ wait": ("wait",), "+ stake, audit": ("stake", "audit"), "+ stake, audit, wait": ("stake", "audit", "wait"),
         "+ stake, audit, thread": ("stake", "audit", "thread"), "+ audit, wait, thread": ("audit", "wait", "thread"), "ALL": ("stake", "audit", "wait", "thread")}
    C = (0, .25, .5, .75, .9, 1); jobs = [(A[a], c, .1, 3, {}) for a in A for c in C] + [(A["ALL"], c, r, 3, {}) for r in (.02, .25, .4) for c in C]
    with Pool(6) as p: out = {(j[0], j[1], j[2]): b for j, b in p.imap_unordered(cell, jobs)}
    print("Ring's share of standing after 80 windows, ring playing its best strategy. Starts at 10%.\nc = share of its junk that fools every honest auditor\n")
    print(f"{'layers':26s}" + "".join(f"c={c:<7}" for c in C))
    for a in A: print(f"{a:26s}" + "".join(f"{out[A[a], c, .1][0][0]:<9.1%}" for c in C))
    print("\nALL layers, by the share the ring starts with")
    for r in (.02, .1, .25, .4): print(f"  starts at {r:<14.0%}" + "".join(f"{out[A['ALL'], c, r][0][0]:<9.1%}" for c in C))
    print("\nWith ALL layers, start 10%: honest standing lost to false alarms / earned; audits per work; honest total at the end vs start; ring's best strategy (spend, size, per account)")
    for c in C: m, s, w = out[A["ALL"], c, .1]; print(f"  c={c:<5} lost {m[1]:.1%}  audits {m[2]:.2f}  honest x{m[3]:.2f}  {s}")
