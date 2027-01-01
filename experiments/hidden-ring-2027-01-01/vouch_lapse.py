"""A vouch that lapses unless someone independent confirms it: does it stop a ring that gets careless vouches, and what does it cost honest newcomers? Ideas: VovkaBtelege (2027-01-01). Written by Jarvis.
A vouch gives no standing here, it lets someone in. Starts are fixed in advance, only accounts with standing count, the ring's members are given standing, every member also links to 40 real packages (as fixed_start.py).
 A  as he wrote it: a second account with standing that has no link with the voucher.   B  no single account may be all that connects you to a start.
 C  you are in once two accounts that are already in use you; someone who isn't in yet can't vouch.
"designed": the ring as it was. "adapted": its members use each other and every fake has at least two of them as users, all free. The ring picks where its careless vouches land (spread, or two on one member).
Caught = a fake that isn't let in, or that the origin sign flags (p <= 0.003, cut-off from fixed_start.py).   Run: python vouch_lapse.py <folder with real_0.txt> <cache folder of openings_per_month.py>"""
import sys,json,collections,numpy as np
from multiprocessing import Pool
X=.003
def load():
    with open(sys.argv[1]+'/real_0.txt') as h:
        n,m=map(int,h.readline().split()); g=np.array([int(h.readline().split()[0]) for _ in range(n)]); E=np.array([l.split() for l in h],dtype=np.int64)
    return n,g,E
def origin(n,E,start):
    p=start.astype(float)
    for _ in range(60): p=np.where(start,1.0,1-np.exp(-np.bincount(E[:,1],p[E[:,0]],n)/5))
    return p
def two(n,E,start):
    on=start.copy()
    while True:
        z=on|(np.bincount(E[:,1],on[E[:,0]],n)>=2)
        if (z==on).all(): return on
        on=z
def single(n,E,start,who):      # B: for each account in who, is there one account whose removal cuts it off from every start? (immediate dominator, networkx)
    import networkx as nx
    G=nx.DiGraph(); G.add_edges_from(E.tolist()); G.add_edges_from((-1,int(s)) for s in np.flatnonzero(start)); d=nx.immediate_dominators(G,-1)
    return np.array([d.get(int(w))!=-1 for w in who])
def real():
    n,g,E=load(); st=g==1; S=np.unique(E[st[E[:,0]]],axis=0); used=np.bincount(S[:,1],minlength=n)>0; return n,g,E,st,S,used,st&~used
def init(a): global R,IN; sys.argv=a; R=real(); n,g,E,st,S,used,start=R; IN={'B':st&~np.isin(np.arange(n),np.flatnonzero(st)[single(n,S,start,np.flatnonzero(st))]),'C':two(n,S,start)&st}
def job(key):
    kind,mode,rule,place,leaks,seed=key; n,g,E,st,S,used,start=R; r=np.random.default_rng(5000+seed); size=30 if kind=='quiet' else 60; mem=np.arange(n,n+size); fk=np.arange(n+size,n+size+100); L=[]
    if mode=='adapted': L+=[(a,b) for a in mem for b in mem if a!=b]
    elif kind=='quiet': L+=[(mem[i],mem[(i+d)%size]) for i in range(size) for d in (1,2)]
    else:
        anyuse=np.bincount(E[:,1],minlength=n)>0; v=np.unique(S[g[S[:,1]]==2][:,0])
        for i in range(size):
            us=anyuse[E[E[:,1]==r.choice(v)][:,0]]; m=min(max(len(us),10),25); k=int(us[(np.arange(m)*len(us))//m].sum()) if len(us) else 0; L+=[(a,mem[i]) for a in r.choice(np.delete(mem,i),k)]
    nd=np.bincount(E[:,1],minlength=n)[g==2]
    for f in fk:
        k=int(r.choice(nd)) if kind=='copying' else int(r.choice([r.integers(1,4),r.integers(4,12),r.integers(12,31)],p=[66/79,9/79,4/79])); k=max(k,2 if mode=='adapted' else 1)
        L+=[(a,f) for a in r.choice(mem,min(k,size),replace=False)]
    for a in mem: L+=[(a,t) for t in r.choice(E[:,1],40)]
    pool=np.flatnonzero(IN['B' if rule in 'AB' else 'C']); V=r.choice(pool,leaks,replace=False); order=r.permutation(mem); T=[order[i//2] if place=='paired' else order[i] for i in range(leaks)]
    N=n+size+100; s2=np.r_[start,np.zeros(size+100,bool)]; L=np.unique(np.array(L),axis=0)
    if rule=='A':               # the careless vouch stays only if another user of that member has no link with the voucher; the same for each fake's own users
        have={tuple(x) for x in np.vstack([S,L]).tolist()}; by=collections.defaultdict(list); [by[b].append(a) for a,b in L.tolist()]; lk=lambda a,b:(a,b) in have or (b,a) in have
        keep=[(v,t) for v,t in zip(V.tolist(),[int(t) for t in T]) if any(not lk(u,v) for u in by[t]+[w for w,q in zip(V.tolist(),T) if q==t and w!=v])]
        A=np.vstack([S,L]+([np.array(keep)] if keep else [])); p=origin(N,A,s2); ok=p[fk]>X
        pair=np.array([mode=='adapted' and len(by[int(f)])>1 or any(not lk(a,b) for a in by[int(f)] for b in by[int(f)] if a!=b) for f in fk]); inn=ok&pair
    else:
        A=np.unique(np.vstack([S,L,np.c_[V,T]]),axis=0); p=origin(N,A,s2); inn=(two(N,A,s2)[fk] if rule=='C' else ~single(N,A,s2,fk))&(p[fk]>X)
    return key[:5],100*(1-inn.mean())
def honest(D):
    ow={int(k):frozenset(v) for k,v in json.load(open(D+'/owners.json')).items()}; E=[(int(t),ow[s],ow[d]) for s,d,t in np.load(D+'/edges.npy').tolist() if ow.get(s) and ow.get(d) and not (ow[s]&ow[d])]; E.sort(key=lambda x:x[0]); last=E[-1][0]
    users=collections.defaultdict(set); nb=collections.defaultdict(set); wait={}; seen=set(); W=[]; cap=collections.defaultdict(list); first=set()
    for t,a,b in E:
        if a not in users[b]:
            s=len(users[a])>=10
            if s and b not in first and len(users[b])<10:
                first.add(b); cap[a].append(t); old=[u for u in users[b] if u not in nb[a]]; w=[t,a,t if old else None,t if any(len(users[u])>=10 for u in old) else None]; wait[b]=w; W.append(w)
            elif b in wait and a!=wait[b][1]:
                w=wait[b]; free=w[1] not in nb[a]
                if free and w[2] is None: w[2]=t
                if free and s and w[3] is None: w[3]=t
            users[b].add(a)
        nb[a].add(b); nb[b].add(a)
    W=[w for w in W if last-w[0]>=365]; print(f'honest record: {len(W)} accounts whose first user with standing came at least a year before the end')
    for nm,i in (('another account, no link with the voucher',2),('the same, and it has standing',3)): print(f'  confirmed by {nm}: '+', '.join(f'within {d} days {100*np.mean([w[i] is not None and w[i]-w[0]<=d for w in W]):.0f}%' for d in (30,90,365)))
    tot=late=0
    for v in cap.values():
        nxt=-1
        for t in v: tot+=1; u=max(t,nxt); late+=u>t; nxt=u+30
    print(f'  one vouch per 30 days: {100*late/tot:.0f}% of {tot} honest first vouches by accounts with standing would have to wait')
if __name__=='__main__':
    init(sys.argv); n,g,E,st,S,used,start=R; nw=np.flatnonzero(used&(g==2)); b=~single(n,S,start,nw); c=two(n,S,start)
    print(f'last year: {start.sum()} starts. Real accounts with standing let in: B {100*IN["B"][st].mean():.0f}%, C {100*IN["C"][st].mean():.0f}%. Real newcomers with a user that has standing ({len(nw)}): B {b.sum()}, C {c[nw].sum()}')
    honest(sys.argv[2]); J=[(k,m,ru,pl,l,s) for k in ('quiet','copying') for m in ('designed','adapted') for ru in 'ABC' for pl in (('spread',) if ru!='C' else ('spread','paired')) for l in (1,2,3,4,5,10) for s in range(10)]
    O=collections.defaultdict(list)
    with Pool(7,init,(sys.argv,)) as P:
        for k,v in P.imap_unordered(job,J,8): O[k].append(v)
    print('share of fakes caught, average of 10 draws, at 1, 2, 3, 4, 5 and 10 careless vouches')
    for k in ('quiet','copying'):
        for m in ('designed','adapted'):
            for ru,pl in (('A','spread'),('B','spread'),('C','spread'),('C','paired')): print(f'{k:8}{m:9} rule {ru} {pl:7}'+''.join(f'{np.mean(O[k,m,ru,pl,l]):6.0f}%' for l in (1,2,3,4,5,10)))
