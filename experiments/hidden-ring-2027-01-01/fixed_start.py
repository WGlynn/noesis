"""How far does a fake ring get if only accounts with standing count, and the accounts where standing starts are fixed before the ring appears?
Sign: p = 1 for a start; for everyone else p = 1 - exp(-(sum of p over the users that have standing)/5). An account is flagged when p <= x. (The formula is the "origin" sign from VovkaBtelege's program; this file is a
separate count, written by Jarvis.) Stand-ins: "standing" = 10 or more users; "start" = an account with standing that no account with standing uses. The ring's members are GIVEN standing.
Free moves the ring always makes here: every member also links to 40 real packages, and one member is used by no other member. Free accounts need no run: an account without standing isn't counted.
Careless vouch: one real account with standing uses one member. Reads real_0.txt to real_3.txt (crates_numbers.py).   Run: python fixed_start.py <folder>"""
import sys,numpy as np
def load(y):
    with open(f'{sys.argv[1]}/real_{y}.txt') as h:
        n,m=map(int,h.readline().split()); g=np.array([int(h.readline().split()[0]) for _ in range(n)]); E=np.array([l.split() for l in h],dtype=np.int64)
    return n,g,E   # g: 1 = 10 or more users, 2 = newcomer, 0 = other
def origin(n,E,start):
    p=start.astype(float)
    for _ in range(60): p=np.where(start,1.0,1-np.exp(-np.bincount(E[:,1],p[E[:,0]],n)/5))
    return p
def world(y,kind,leaks,own,r):
    n,g,E=Y[y]; st=g==1; S=E[st[E[:,0]]]; used=np.bincount(S[:,1],minlength=n)>0; start=st&~used; L=[]
    size=30 if kind=='quiet' else 60; mem=np.arange(n,n+size); fk=np.arange(n+size,n+size+100)
    if kind=='quiet': L+=[(mem[i],mem[(i+d)%size]) for i in range(size) for d in (1,2)]
    else:                       # as many member-users as a real account that vouched for a newcomer has users who have users themselves
        anyuse=np.bincount(E[:,1],minlength=n)>0; v=np.unique(S[g[S[:,1]]==2][:,0])
        for i in range(size):
            us=anyuse[E[E[:,1]==r.choice(v)][:,0]]; m=min(max(len(us),10),25); k=int(us[(np.arange(m)*len(us))//m].sum()) if len(us) else 0
            L+=[(a,mem[i]) for a in r.choice(np.delete(mem,i),k)]
    L=[(a,b) for a,b in L if b!=mem[0]]                                     # one member nobody in the ring uses
    nd=np.bincount(E[:,1],minlength=n)[g==2]
    for f in fk:
        k=int(r.choice(nd)) if kind=='copying' else int(r.choice([r.integers(1,4),r.integers(4,12),r.integers(12,31)],p=[66/79,9/79,4/79]))
        L+=[(a,f) for a in r.choice(mem,min(k,size),replace=False)]
    for a in mem: L+=[(a,t) for t in r.choice(E[:,1],40)]                    # free links to real packages
    for b in r.choice(mem,leaks,replace=False): L.append((r.choice(np.flatnonzero(st)),b))   # careless vouches
    N=n+size+100; A=np.unique(np.vstack([S,np.array(L)]),axis=0); s2=np.r_[start,np.zeros(size+100,bool)]; s2[r.choice(mem,own,replace=False)]=True
    p=origin(N,A,s2); return p[fk],[p[:n][used&(g==k)] for k in (2,1,0)]       # honest side: accounts that already had a user with standing
Y={y:load(y) for y in range(4)}; sh=lambda v,x:100*np.mean(v<=x)
G=[0,.0001,.0003,.001,.002,.003,.005,.0075,.01,.02,.03,.05,.1]; H=[[world(y,'quiet',0,0,np.random.default_rng(10*y+s))[1] for s in range(5)] for y in (1,2,3)]
x=max([c for c in G if max(np.mean([sh(h[k],c) for h in hs]) for hs in H for k in range(3))<=5],default=None); print('cut-off picked on the three earlier years (at most 5% of each honest group flagged):',x)
print('last year, 20 draws each. newcomers with a user that has standing:',int((lambda n,g,E:(np.isin(np.arange(n),E[g[E[:,0]]==1][:,1])&(g==2)).sum())(*Y[0])))
for kind in ('quiet','copying'):
    for leaks,own in ((0,0),(1,0),(2,0),(3,0),(5,0),(10,0),(30,0),(0,1),(0,3)):
        R=[world(0,kind,leaks,own,np.random.default_rng(1000+s)) for s in range(20)]; c=[sh(f,x) for f,_ in R]; h=[np.mean([sh(q[k],x) for _,q in R]) for k in range(3)]
        print(f'{kind:8} careless vouches {leaks:2}  starts the ring owns {own} | fakes flagged {np.mean(c):4.0f}% ({min(c):.0f} to {max(c):.0f}) | honest flagged: newcomers {h[0]:.1f}%, established {h[1]:.1f}%, others {h[2]:.1f}%',flush=True)
