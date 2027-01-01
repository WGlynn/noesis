"""A limit that never lifts, counted in earnings: every counted use takes 1 unit of room from the account that made it and from every account on the route back to a start.
Limits by flow from trusted starts, and the bound on what bad accounts can take, are Raph Levien's (Advogato, 2000). Vouching capacity for this problem: VovkaBtelege. Count on real crates.io accounts: Jarvis, 2027-01-01.
Honest accounts ask for 1 unit per account with standing that uses them; the ring asks for all it can get. Maximum flow = the best routing there is, with all uses known at once. limit_by_date.py plays the same rule in date order.
Run: python earning_limit.py <folder with real_0..3.txt>"""
import sys,numpy as np
from multiprocessing import Pool
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import maximum_flow
NO=10**8; M,F=60,100                    # no limit; ring members and fakes
def load(y):
    with open(f'{sys.argv[1]}/real_{y}.txt') as h:
        n,m=map(int,h.readline().split()); g=np.array([int(h.readline().split()[0]) for _ in range(n)]); E=np.array([l.split() for l in h],dtype=np.int64)
    st=g==1; S=np.unique(E[st[E[:,0]]],axis=0); used=np.bincount(S[:,1],minlength=n)>0; return n,g,S,st,used,st&~used
def flow(N,A,s,cap,sinks,dem):          # cap: room per account; sinks/dem: who asks for how much
    a,b=2*N,2*N+1; who=np.flatnonzero(s); cap=np.minimum(np.broadcast_to(cap,(N,)),NO); r=np.r_[2*A[:,0]+1,2*np.arange(N),np.full(len(who),a),2*sinks+1]; q=np.r_[2*A[:,1],2*np.arange(N)+1,2*who,np.full(len(sinks),b)]
    v=np.r_[cap[A[:,0]],cap,cap[who],dem].astype(np.int32); return maximum_flow(csr_matrix((v,(r,q)),shape=(2*N+2,2*N+2)),a,b).flow_value
def honest(a):
    y,c=a; n,g,S,st,used,start=load(y); new=used&(g==2); d=np.bincount(S[:,1],minlength=n); al=np.flatnonzero(used); old=np.flatnonzero(used&~new); nw=np.flatnonzero(new)
    h=flow(n,S,start,c,al,d[al]); l=h-flow(n,S,start,c,old,d[old]); w=flow(n,S,start,c,nw,d[nw]); return f'  year -{y} limit {c:4}: newcomers served first {w}/{d[nw].sum()}, served last {l}/{d[nw].sum()} | all honest uses paid {100*h/d[al].sum():.0f}% of {d[al].sum()}, the most {start.sum()} starts can ever pay {100*min(1,start.sum()*c/d[al].sum()):.0f}%'
def ring(a):                            # the limit sits on everybody, or only on accounts that came later than `back` years ago (starts fixed then too)
    back,c,k=a; n,g,S,st,used,start=load(0); d=np.bincount(S[:,1],minlength=n); cap=np.full(n,c); s=start
    if back:
        n1,_,S1,st1,_,start1=load(back); on=start1.copy()
        while True:
            z=on.copy(); z[S1[on[S1[:,0]],1]]=True
            if (z==on).all(): break
            on=z
        s=np.zeros(n,bool); s[:n1]=start1; cap[:n1][on&st1]=NO
    N=n+M+F; mem=np.arange(n,n+M); z=np.arange(n,N); al=np.flatnonzero(used); R=np.array([(x,y) for x in mem for y in z if x!=y]); s2=np.r_[s,np.zeros(M+F,bool)]; c2=np.r_[cap,np.full(M+F,c)]; ask=np.full(M+F,10**6)
    if k=='honest': return a,100*flow(n,S,s,cap,al,d[al])/d.sum()
    if k=='owns':   v=int(np.flatnonzero(cap==NO)[0]) if back else int(np.flatnonzero(s)[0]); return a,flow(N,np.vstack([S,R,np.c_[np.full(M+F,v),z]]),s2,c2,z,ask)
    o=[]
    for seed in range(5):
        r=np.random.default_rng(100*k+seed); o.append(flow(N,np.vstack([S,R,np.c_[r.choice(np.flatnonzero(st),k,replace=False),r.choice(mem,k,replace=False)]]),s2,c2,z,ask))
    return a,np.mean(o)
def lockout(k):                         # the ring fills the room first, then newcomers ask: uses newcomers lose, careless accounts drawn from those that vouch for newcomers
    n,g,S,st,used,start=load(0); nw=np.flatnonzero(used&(g==2)); d=np.bincount(S[:,1],minlength=n); op=np.unique(S[np.isin(S[:,1],nw),0]); base=flow(n,S,start,10,nw,d[nw]); o=[]
    for V in ([[v] for v in op] if k==1 else [np.random.default_rng(s).choice(op,k,replace=False) for s in range(20)]):
        A=np.vstack([S,np.c_[V,np.arange(n,n+k)]]); s2=np.r_[start,np.zeros(k,bool)]; z=np.arange(n,n+k); x=flow(n+k,A,s2,10,z,np.full(k,10**6)); o.append(base-flow(n+k,A,s2,10,np.r_[nw,z],np.r_[d[nw],np.full(k,10**6)])+x)
    return f'  {k} careless accounts: {np.mean(o):.1f} of {base} uses lost on average, worst draw {max(o)}'
if __name__=='__main__':
    with Pool(4) as P:
        print('honest side, limit on everybody, all uses known at once'); [print(l,flush=True) for l in P.imap(honest,[(y,c) for y in range(4) for c in (10,30,100,200,500,1000)])]
        K=('honest',1,2,3,5,10,'owns'); J=[(b,c,k) for b in (0,1,3) for c in (10,100) for k in K]; O=dict(P.map(ring,J,1)); print('share of honest uses paid | most units a ring of 60 members and 100 fakes takes at 1, 2, 3, 5, 10 careless accounts (5 draws) | if it owns one old account instead')
        for b in (0,1,3):
            for c in (10,100): print(f"  limit {c:3} "+(f'only on accounts later than {b} year(s) ago' if b else 'on everybody')+f": {O[b,c,'honest']:.1f}% | "+'  '.join(f'{O[b,c,k]:.0f}' for k in K[1:-1])+f" | {O[b,c,'owns']}",flush=True)
        print('a ring that fills the room first, limit 10, last year, best routing'); [print(l) for l in P.imap(lockout,(1,3,10))]
