"""stack.py after the review (exploratory). The ring may cut junk small and keep doing real work that honest people back.
The repair: check a flat share of works whatever their size, no thread. Run: python repaired.py"""
import itertools, random, sys
from multiprocessing import Pool

T, GROW, X, AUDIT, WAIT, SPOT, FALSE, ODD, ODDP, JURY = 80, .02, 9, .12, 4, .8, .05, .02, .6, 5

def run(layers, c, r0, strat, seed, spot=SPOT, false=FALSE, audit=AUDIT, bar=3, flat=True, works_too=True):
    stake, audits, wait, thread = (k in layers for k in ("stake", "audit", "wait", "thread"))
    spend, size, split = strat                       # share of standing used per window, size of each junk work, standing per ring account
    rng = random.Random(seed); W = WAIT if wait else 1
    free, ring, made, backed = [], [], [], []        # per account: unlocked standing, is ring, works authored, works vouched for
    def account(is_ring, s=0.):
        free.append(s); ring.append(is_ring); made.append([]); backed.append([]); return len(free) - 1
    for _ in range(300): account(False, rng.expovariate(.3))
    H = sum(free); R = H * r0 / (1 - r0)
    honest = list(range(len(free))); crew = [account(True, R / max(1, round(R / split))) for _ in range(max(1, round(R / split)))]
    veterans = len(crew); works, pending = [], []                          # work: [size, ring?, fools everyone?, author, [(account, locked)], due, state]  state 0 waiting 1 counted 2 junk
    locked = {False: 0., True: 0.}; earned = {False: 0., True: 0.}; lost = 0.; panels = 0
    total = lambda side: sum(f for f, k in zip(free, ring) if k == side) + locked[side]
    def judge(w, share):
        nonlocal panels
        panels += 1; bad = 0; odd = w[2]
        for _ in range(JURY):
            if rng.random() < share: bad += not (w[1] or w[7])                                   # ring members clear their own and condemn others
            else: bad += rng.random() < ((0 if odd else spot) if w[1] else (ODDP if odd else false))
        return bad >= bar
    def add(side, v, author, backers, t):
        w = [v, side, rng.random() < (c if side else ODD), author, backers, t + W, 0, not side and ring[author]]; works.append(w); pending.append(w); made[author].append(w)
        for a, amt in backers: free[a] -= amt; locked[side] += amt; backed[a].append(w)
        return w
    for t in range(T):
        still = []
        for w in pending:
            if w[6] == 2: continue
            if w[5] > t: still.append(w); continue
            w[6] = 1; free[w[3]] += w[0]; earned[bool(ring[w[3]])] += w[0]
            for a, amt in w[4]: free[a] += amt; locked[w[1]] -= amt
        pending[:] = still
        h, r = total(False), total(True); share = r / (h + r) if h + r else 0
        if share > .9: break                                                           # the ring has won; stop early
        new, want = [], GROW * (h + r if works_too else h)
        weights = [max(0., free[a]) for a in honest]; order = rng.choices(honest, weights=weights, k=4000) if sum(weights) > 0 else []; i = 0
        while want > 0 and i < len(order) - 40:
            v = rng.expovariate(1); need = X * v if stake else 0; got = []; names = set()
            while (need > 1e-9 or len(got) < 3) and i < len(order):
                a = order[i]; i += 1
                if a in names: continue
                names.add(a); amt = min(need, free[a] * .5) if stake else 0; need -= amt; got.append((a, amt))
            if need > 1e-9: break
            author = rng.choice(crew[:veterans]) if works_too and rng.random() < share else rng.choice(honest) if rng.random() < .6 else account(False)
            if not ring[author] and author == len(free) - 1 and not made[author] and free[author] == 0: honest.append(author)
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
            queue = [w for w in new if rng.random() < (audit if flat else 1 - (1 - audit) ** w[0])]; seen = set(map(id, queue))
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

SAW, C, SEEDS = ("stake", "audit", "wait"), (0, .25, .5, .75, .95), 6
STRATS = [(1., 1., 9.), (1., .1, .9), (0., 1., 9.)]     # whole junk, junk cut to a tenth, no junk at all
def cell(job):
    c, r0, kw = job; best = None
    for s in STRATS:
        runs = [run(SAW, c, r0, s, k, **dict(kw)) for k in range(SEEDS)]; m = sum(x[0] for x in runs) / SEEDS
        if best is None or m > best[0]: best = (m, min(x[0] for x in runs), max(x[0] for x in runs), s[1] if s[0] else 0, sum(x[2] for x in runs) / SEEDS, sum(x[1] for x in runs) / SEEDS)
    return best
if __name__ == "__main__":
    rows = [("as published: check chance grows with size, ring only does junk", .1, dict(audit=.12, flat=False, works_too=False)), ("same, ring also does real work", .1, dict(audit=.12, flat=False)),
            ("repaired: 12% of works checked", .1, dict(audit=.12)), ("repaired: 25% of works checked", .1, dict(audit=.25)), ("repaired: 50% of works checked", .1, dict(audit=.5)), ("repaired: 25% checked, 4 of 5 votes to condemn", .1, dict(audit=.25, bar=4)), ("repaired: 50% checked, 4 of 5", .1, dict(audit=.5, bar=4)),
            ("repaired: 25% checked, ring starts at 20%", .2, dict(audit=.25)), ("repaired: 25% checked, 4 of 5, ring starts at 20%", .2, dict(audit=.25, bar=4))]
    jobs = [(c, r, tuple(k.items())) for _, r, k in rows for c in C]
    with Pool(6) as p: res = p.map(cell, jobs, chunksize=1)
    print("Use rule + stakes + checks + waiting, no thread. Ring's best of: whole junk, junk cut to a tenth, no junk. Mean of 6 seeds [lowest-highest]\n" + f"{'':64s}" + "".join(f"c={c:<16}" for c in C))
    for i, (n, *_ ) in enumerate(rows): print(f"{n:64s}" + "".join(f"{b[0]:5.1%} [{b[1]:.0%}-{b[2]:.0%}]".ljust(18) for b in res[i * len(C):(i + 1) * len(C)]))
    print("\nThe ring's best move (junk = whole pieces, small = cut to a tenth, none = only real work)")
    for i, (n, *_ ) in enumerate(rows): print(f"{n:64s}" + "".join({1.: "junk", .1: "small", 0: "none"}[b[3]].ljust(18) for b in res[i * len(C):(i + 1) * len(C)]))
    print("\nhonest standing lost to false alarms / earned, at c=0:", "; ".join(f"row {i + 1} {res[i * len(C)][5]:.1%}" for i, (n, *_ ) in enumerate(rows)))
