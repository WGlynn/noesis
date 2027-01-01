"""Let newcomers in right away but keep it small until a second person confirms. How much does a ring get per careless vouch, and how many honest newcomers are held up?
Question by Jarvis, built on VovkaBtelege's ideas (a vouch on probation, a vouching capacity). Starts are fixed in advance, only accounts with standing count (10 or more users as a stand-in), real crates.io accounts, last year.
 Rule: you are fully in once two fully-in accounts use you. Before that, each fully-in account can release at most c units in total for people who aren't in yet (1 unit = 1 use by a fully-in account).
Ring: 60 members and 100 fakes, members use each other and every fake (free). It picks where its careless vouches land.   Run: python small_until_confirmed.py <folder with real_0.txt>"""
import sys,numpy as np
with open(sys.argv[1]+'/real_0.txt') as h:
    n,m=map(int,h.readline().split()); g=np.array([int(h.readline().split()[0]) for _ in range(n)]); E=np.array([l.split() for l in h],dtype=np.int64)
st=g==1; S=np.unique(E[st[E[:,0]]],axis=0); used=np.bincount(S[:,1],minlength=n)>0; start=st&~used; new=used&(g==2); M,F=60,100; N=n+M+F; mem=np.arange(n,n+M); fk=np.arange(n+M,N)
RING=np.array([(a,b) for a in mem for b in np.r_[mem,fk] if a!=b]); s2=np.r_[start,np.zeros(M+F,bool)]
def two(N,A,s):
    on=s.copy()
    while True:
        z=on|(np.bincount(A[:,1],on[A[:,0]],N)>=2)
        if (z==on).all(): return on
        on=z
def paid(N,A,s,c):              # units each account gets at once under D1
    on=two(N,A,s); u=np.bincount(A[:,1],on[A[:,0]],N); w=A[on[A[:,0]]&~on[A[:,1]]]; u[~on]=0
    w=w[np.lexsort((w[:,1],w[:,0]))]; first=np.r_[True,w[1:,0]!=w[:-1,0]] if len(w) else np.zeros(0,bool); pos=np.arange(len(w))-np.maximum.accumulate(np.where(first,np.arange(len(w)),0))
    k=w[pos<c]; return u+np.bincount(k[:,1],minlength=N),on
def leak(k,place,pool,r): V=r.choice(pool,k,replace=False); o=r.permutation(mem); return np.c_[V,[o[i//2] if place=='paired' else o[i] for i in range(k)]]
K=(1,2,3,5,10); u0=np.bincount(S[:,1],minlength=n); on0=two(n,S,start); print(f'{start.sum()} starts, {used.sum()} real accounts with a user that has standing, {new.sum()} of them newcomers; fully in by two: {on0[used].sum()} and {on0[new].sum()}')
print('\nhonest side (newcomers served last), then units the ring gets at once at 1, 2, 3, 5, 10 careless vouches (average of 10 draws)')
for c in (1,3,10):
    u,on=paid(n,S,start,c); print(f'c={c:2}: newcomers who earn from day one {100*(u[new]>0).mean():.0f}%, all accounts {100*(u[used]>0).mean():.0f}% | share of their uses paid at once: newcomers {100*u[new].sum()/u0[new].sum():.0f}%, all {100*u[used].sum()/u0[used].sum():.0f}%')
    for place in ('spread','paired'):
        R=[[paid(N,np.vstack([S,RING,leak(k,place,np.flatnonzero(on0&st),np.random.default_rng(100*k+s))]),s2,c)[0][n:].sum() for s in range(10)] for k in K]; print(f'      ring, {place:6}: '+'  '.join(f'{np.mean(x):6.0f}' for x in R))
