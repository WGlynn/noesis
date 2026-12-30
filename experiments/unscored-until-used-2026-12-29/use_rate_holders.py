"""Table inputs re-measured under the rule as written (user must be a holder; one parent per post)."""
import json, sys, collections, datetime as dt, numpy as np, heapq
D=sys.argv[1]
e=np.load(D+"/edges.npy"); ow={int(k):frozenset(v) for k,v in json.load(open(D+"/owners.json")).items()}
cr={int(k):int(v) for k,v in np.load(D+"/created.npy").tolist()}
day=lambda y,m=1,d=1: dt.date(y,m,d).toordinal()
E=[(t,s,d) for s,d,t in e.tolist() if ow.get(s) and ow.get(d) and not (ow[s]&ow[d])]
E.sort()
print("edges",len(e),"unrelated edges",len(E),"first",dt.date.fromordinal(E[0][0]),"last",dt.date.fromordinal(E[-1][0]))
stands={}
for t,s,d in E:
    for a in ow[d]: stands.setdefault(a,t)
seeds83=sorted(a for a,t in stands.items() if t<day(2015))
def opened(edges,seeds):
    """earliest day each package is open, early uses kept: bottleneck shortest path"""
    byowner=collections.defaultdict(list)
    for t,s,d in edges:
        for a in ow[s]: byowner[a].append((t,d))
    H={}; O={}; q=[(0,a) for a in seeds]; heapq.heapify(q)
    while q:
        t,a=heapq.heappop(q)
        if a in H: continue
        H[a]=t
        for u,d in byowner[a]:
            x=max(t,u)
            if x<O.get(d,1<<60):
                O[d]=x
                for b in ow[d]:
                    if b not in H: heapq.heappush(q,(x,b))
    return H,O
def table(name,O,cutoff=day(2021,7,1)):
    pop=[c for c,t in cr.items() if t<=cutoff]
    out=[]
    for lab,L in (("1y",365),("3y",1095),("ever",1<<50)):
        u=sum(1 for c in pop if c in O and max(0,O[c]-cr[c])<=L)/len(pop)
        out.append(f"{lab}: u={u:.3%} ring10->{.1/(.1+.9*u):.1%} half at {u/(1+u):.1%}")
    print(f"{name:62s}",' | '.join(out))
any_={}
for t,s,d in E: any_.setdefault(d,t)
table("any unrelated user (the draft's rows)",any_)
rng=np.random.default_rng(2)
ten=[seeds83[i] for i in rng.choice(len(seeds83),10,replace=False)]
H,O=opened(E,seeds83); table("user must be a holder, 83 starters",O); print("   holders",len(H))
H,O=opened(E,ten); table("user must be a holder, 10 starters",O); print("   holders",len(H))
# one parent per post
bysrc=collections.defaultdict(list)
for t,s,d in E: bysrc[s].append((t,d))
for lab in ("one post per package, names one random unrelated dependency","one post per package per day it adds dependencies"):
    r=np.random.default_rng(5); E1=[]
    for s,l in bysrc.items():
        if lab.startswith("one post per package,"):
            t,d=l[r.integers(len(l))]; E1.append((t,s,d))
        else:
            g=collections.defaultdict(list)
            for t,d in l: g[t].append(d)
            for t,ds in g.items(): E1.append((t,s,ds[r.integers(len(ds))]))
    E1.sort(); a1={}
    for t,s,d in E1: a1.setdefault(d,t)
    table(lab+" (any user)",a1)
    H,O=opened(E1,seeds83); table("   same, user must be holder",O); print("   holders",len(H))
end=E[-1][0]
pop=list(cr); print("ALL packages in the dump, not only pre-2021-07:",len(pop),"with any unrelated user so far:",sum(c in any_ for c in pop)/len(pop))
H,O=opened(E,seeds83); print("   and opened by a holder:",sum(c in O for c in pop)/len(pop))
