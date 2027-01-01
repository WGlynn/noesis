"""One vouch lets a newcomer in on probation; they graduate once N accounts older than 90 days with no tie to the voucher use their work within 60 days. Idea: VovkaBtelege (2027-01-01). Count: Jarvis.
How many honest newcomers graduate, and does a ring that copies real accounts? Use = a dated dependency by an unrelated account. Ties: mild = no link with the voucher either way; popular = also no shared dependency, leaving out the 200 most used accounts; full = no shared dependency at all.
Run: python utility_threshold.py <folder with real_0.txt> <cache folder of openings_per_month.py>"""
import sys,json,collections,numpy as np
if __name__=='__main__':
    ow={int(k):frozenset(v) for k,v in json.load(open(sys.argv[2]+'/owners.json')).items()}
    E=[(int(t),ow[s],ow[d]) for s,d,t in np.load(sys.argv[2]+'/edges.npy').tolist() if ow.get(s) and ow.get(d) and not (ow[s]&ow[d])]; E.sort(key=lambda x:x[0]); last=E[-1][0]
    born={}; uses=collections.defaultdict(dict); users=collections.defaultdict(dict)        # first day of each link
    for t,a,b in E:
        born.setdefault(a,t); born.setdefault(b,t); uses[a].setdefault(b,t); users[b].setdefault(a,t)
    def standing_day(a): d=sorted(users[a].values()); return d[9] if len(d)>=10 else 10**9
    SD={a:standing_day(a) for a in born}; TOP=set(sorted(born,key=lambda a:-len(users[a]))[:200]); READ=(('mild','mild distance'),('popular','no shared dependency, 200 most used left out'),('full','no shared dependency'),('stand','mild distance, confirming account has standing itself'))
def conf(b,v,T,full,early):     # days after the vouch at which each different confirming account arrives
    out=[]
    for u,t in users[b].items():
        if u==v or t-born[u]<90 or (t<T and not early): continue
        if uses[u].get(v,10**9)<=max(t,T) or uses[v].get(u,10**9)<=max(t,T): continue
        if full=='stand' and SD[u]>max(t,T): continue
        if full in ('popular','full') and any(x!=b and (full=='full' or x not in TOP) and uses[v].get(x,10**9)<=max(t,T) and d<=max(t,T) for x,d in uses[u].items()): continue
        out.append(max(t-T,0))
    return sorted(out)
def report(name,L):
    print(f'{name}: {len(L)}')
    for early in (False,True):
        for full,nm in READ:
            C=[conf(b,v,T,full,early) for b,v,T in L]; print('   '+('earlier users count too' if early else 'from the vouch on      ')+', '+nm+': '+'  '.join(f'N={k}: {100*np.mean([len(c)>=k and c[k-1]<=60 for c in C]):3.0f}%' for k in (1,2,3,5)))
def honest():
    def first_vouch(b,ok): 
        L=[(t,u) for u,t in users[b].items() if ok(u,t)]; return min(L,key=lambda x:x[0]) if L else None
    new=[b for b in born if 90<=last-born[b]<=340 and 1<=len(users[b])<10]; L47=[(b,)+first_vouch(b,lambda u,t:SD[u]<=last)[::-1] for b in new if first_vouch(b,lambda u,t:SD[u]<=last)]
    report('last year\'s newcomers with a user that has standing',L47); report('  of them, vouched for at least 60 days before the end of the record',[x for x in L47 if last-x[2]>=60])
    late=[sum(t<=T+60 for u,t in users[b].items() if u!=v) for b,v,T in L47]; print(f'   of these {len(L47)}, {sum(x>0 for x in late)} have any second user at all within 60 days of the vouch')
    allb=[(b,)+first_vouch(b,lambda u,t:SD[u]<=t)[::-1] for b in born if first_vouch(b,lambda u,t:SD[u]<=t)]; allb=[x for x in allb if last-x[2]>=60 and sum(t<x[2] for t in users[x[0]].values())<10]
    report('whole record, accounts whose first user with standing came at least 60 days before the end',allb)
# the ring, on last year's links
with open(sys.argv[1]+'/real_0.txt') as h:
    n,m=map(int,h.readline().split()); N0=np.array([h.readline().split() for _ in range(n)],float); R=np.array([l.split() for l in h],dtype=np.int64)
g=N0[:,0].astype(int); age=N0[:,2]; st=g==1; S=R[st[R[:,0]]]; by=collections.defaultdict(set); of=collections.defaultdict(set)
for a,b in R.tolist(): by[b].add(a); of[a].add(b)
op=np.unique(S[g[S[:,1]]==2][:,0]); nd=np.array([len(by[b]) for b in np.flatnonzero(g==2)])
def ring(k,need,full,adapt,r):
    size=60; mem=list(range(n,n+size)); fk=list(range(n+size,n+size+100)); U=collections.defaultdict(set); O=collections.defaultdict(set); A={}
    def link(a,b): U[b].add(a); O[a].add(b)
    for i in mem:
        v=int(r.choice(op)); A[i]=age[v]; us=[len(by[u])>0 for u in by[v]]; z=min(max(len(us),10),25)
        for q in range(z):
            if us and us[q*len(us)//z]: x=int(r.choice(mem)); (x!=i) and link(x,i)
        for t in r.choice(R[:,1],min(len(of[v]),60)): link(i,int(t))
    for f in fk:
        A[f]=100
        for x in r.choice(mem,min(int(r.choice(nd)),size),replace=False): link(int(x),f)
    V=[int(v) for v in r.choice(np.flatnonzero(st),k,replace=False)]; T=[int(x) for x in r.choice(mem,k,replace=False)]
    if adapt:                   # every member vouches for everyone. Quiet accounts, made 90 days ahead: mild distance needs 2N in all (N use the members that were let in by mistake, N use everybody else); full distance here N for each member and fake
        for a in mem:
            for b in mem+fk: (a!=b) and link(a,b)
        q=n+size+100
        if full:
            for b in mem+fk:
                for _ in range(need): A[q]=91; link(q,b); q+=1
        else:
            for w in range(2*need):
                A[q]=91
                for b in (T if w<need else [x for x in mem+fk if x not in T]): link(q,b)
                q+=1
    memo={}
    def outs(a):
        if a not in memo: memo[a]=of[a]|O[a]
        return memo[a]
    def far(u,v,b): return u!=v and u not in outs(v) and v not in outs(u) and not (full and (outs(u)&outs(v))-{b})
    full_in=set(); todo=[(v,t) for v,t in zip(V,T)]
    for v,t in zip(V,T): O[v].add(t)
    while todo:
        v,b=todo.pop()
        if b in full_in or b<n: continue
        if sum(A.get(u,0)>=90 and far(u,v,b) for u in U[b])>=need: full_in.add(b); todo+=[(b,x) for x in O[b] if x>=n]
    return 100*(1-np.mean([f in full_in for f in fk]))
def cell(a): adapt,full,q,k=a; return a,np.mean([ring(k,q,full,adapt,np.random.default_rng(700+s)) for s in range(20)])
if __name__=='__main__':
    from multiprocessing import Pool; honest()
    J=[(a,f,q,k) for a in (False,True) for f in (False,True) for q in (1,2,3,5) for k in (1,3,10)]
    with Pool(6) as P: O=dict(P.map(cell,J,1))
    print('ring that copies real accounts: share of fakes that do NOT graduate, 20 draws, at 1, 3 and 10 careless vouches')
    for a in (False,True):
        for f in (False,True): print('   '+('adapted      ' if a else 'as it was    ')+('full distance' if f else 'mild distance')+': '+' | '.join(f'N={q}: '+' '.join(f'{O[a,f,q,k]:3.0f}%' for k in (1,3,10)) for q in (1,2,3,5)))
