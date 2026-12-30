import json, sys, collections, datetime as dt, numpy as np
D=sys.argv[1]
e=np.load(D+"/edges.npy"); ow={int(k):frozenset(v) for k,v in json.load(open(D+"/owners.json")).items()}
day=lambda y,m=1,d=1: dt.date(y,m,d).toordinal(); L=day(2020)
E=[(t,s,d) for s,d,t in e[e[:,2]<L+365].tolist() if ow.get(s) and ow.get(d) and not (ow[s]&ow[d])]
first={}
for t,s,d in E:
    if t<L:
        for a in ow[d]: first.setdefault(a,t)
pool=sorted(first)
def reach(adj,seeds,skip=None):
    H=set(seeds); q=collections.deque(seeds); O=set(); path={a:() for a in seeds}
    par={}
    while q:
        a=q.popleft()
        for s,d in adj.get(a,()):
            if s==skip or d==skip or d in O: continue
            O.add(d)
            for b in ow[d]:
                if b not in H: H.add(b); par[b]=(a,s,d); q.append(b)
    return H,par
for days in (90,365):
    adj=collections.defaultdict(list)
    for t,s,d in E:
        if L<=t<L+days:
            for a in ow[s]: adj[a].append((s,d))
    for k in (2,10,30):
        W=[];N=[]
        for draw in range(40):
            seeds=[pool[i] for i in np.random.default_rng(100*k+draw).choice(len(pool),k,replace=False)]
            H,par=reach(adj,seeds); g=len(H)-k
            if g<20: continue
            sz=collections.Counter()
            for b in par:
                x=b; seen=set()
                while x in par: a,s,d=par[x]; seen|={s,d}; x=a
                for y in seen: sz[y]+=1
            best=0
            for x,c in sz.most_common():
                if c<=best: break
                H2,_=reach(adj,seeds,x); best=max(best,g-(len(H2)-k))
            W.append(best/g); N.append(g)
        print(f"day {days}, {k} starters: {len(W)}/40 draws reached 20+ new holders"+(f" (median {np.median(N):.0f}); one refuted post closes, worst case: median {np.median(W):.1%}, max {max(W):.1%}; draws losing over a third: {np.mean(np.array(W)>1/3):.0%}" if W else ""),flush=True)
