"""Does growth expose a fake group? One owner adds N fakes to the real crates.io links, in three shapes. Scanner: the 60 most active accounts, alarm when
over 40% of their links stay among themselves (idea and scanner: VovkaBtelege). Also a kinder scanner that is told who belongs together.
Reads real_0.txt from crates_numbers.py.   Run: python growth_on_real_links.py <folder with real_0.txt> [ring|quiet|cells]"""
import sys,numpy as np
with open(sys.argv[1]+'/real_0.txt') as h:
    n,m=map(int,h.readline().split()); [h.readline() for _ in range(n)]; R=np.array([l.split() for l in h],dtype=np.int64)
od=np.bincount(R[:,0],minlength=n); od=od[od>0]; act=np.bincount(R[:,0],minlength=n)+np.bincount(R[:,1],minlength=n)
def share(X,S):
    a=S[X[:,0]]; b=S[X[:,1]]; return (a&b).sum()/max((a|b).sum(),1)
def top(X,N,k):
    c=np.bincount(X.ravel(),minlength=N); S=np.zeros(N,bool); S[np.argsort(-c,kind='stable')[:k]]=True; return S
S0=top(R,n,60); print(f'real links alone: his scanner reads {share(R,S0)*100:.0f}% (alarm over 40%)')
print('shape N | his scanner: alarms of 20, reading, fakes among its 60 | told who belongs together: alarms, inside share (average, highest)')
for shape in (sys.argv[2:] or ['ring','quiet','cells']):
    for N in (4,16,60,100,300,1000):
        al=bl=0; rd=[]; inn=[]; sh=[]
        for seed in range(20):
            r=np.random.default_rng(1000*N+seed); f=np.arange(n,n+N); E=[]
            for i in range(N):
                if shape=='cells': g=[j for j in range(i//4*4,i//4*4+4) if j!=i]; k=3
                else: g=[j for j in range(N) if j!=i] if N<=60 else r.integers(0,N,12); g=[j for j in dict.fromkeys(np.asarray(g).tolist()) if j!=i]; k=min(4 if shape=='ring' else 2,len(g))
                E+=[(n+i,n+int(j)) for j in r.choice(g,k,replace=False)]
                if shape!='ring': E+=[(n+i,int(t)) for t in np.unique(r.choice(R[:,1],int(r.choice(od))))]
            E=np.array(E); 
            # only links touching the scanned set matter: top 60 over everything
            c=act.copy(); c=np.r_[c,np.zeros(N,int)]; c+=np.bincount(E.ravel(),minlength=n+N); S=np.zeros(n+N,bool); S[np.argsort(-c,kind='stable')[:60]]=True
            a=S[R[:,0]];b=S[R[:,1]];a2=S[E[:,0]];b2=S[E[:,1]]; v=((a&b).sum()+(a2&b2).sum())/((a|b).sum()+(a2|b2).sum()); rd.append(v); al+=v>.4; inn.append(S[n:].sum())
            if shape=='cells':
                cell=(E[:,0]-n)//4; ins=E[:,1]>=n; q=np.bincount(cell[ins],minlength=N//4)/np.bincount(cell,minlength=N//4); sh.append(q.mean()); bl+=(q>.4).mean()
            else: q=(E[:,1]>=n).mean(); sh.append(q); bl+=q>.4
        print(f'{shape:6}{N:5} | {al:2}/20  {np.mean(rd)*100:4.0f}%  {np.mean(inn):4.1f} | {bl:4.1f}/20  {np.mean(sh)*100:4.0f}% {max(sh)*100:4.0f}%',flush=True)
