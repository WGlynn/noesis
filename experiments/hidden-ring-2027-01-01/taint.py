"""Undo a fake later and freeze its voucher (VovkaBtelege, 2027-01-01). His rule: the fake and what it let in is undone, its voucher can't vouch for 180 days. Wider versions (Jarvis): also go k levels up the vouch tree and undo everything below.
What is left of a ring, what does one found fake do to honest accounts, what do mistakes do, and can it be used as a weapon? Vouch = first user with standing (10+ users) at the time. Who finds the fakes is assumed, not modelled.
Count: Jarvis; exact ring count, best shapes, tie ranges and the independent-route rule come from the two checks of 2027-01-01. Run: python taint.py <cache folder of openings_per_month.py>"""
import sys,json,itertools,numpy as np
from collections import defaultdict
def shape(n,pat):                                              # accounts on level d let in pat[d % len(pat)] others; account 0 is the one the careless honest account vouched for
    par=[-1]; lev=[0]
    while len(par)<n:
        nx=[]
        for d in lev:
            for _ in range(pat[DEP[d]%len(pat)] if d else pat[0]):
                if len(par)<n: DEP[len(par)]=DEP[d]+1; nx.append(len(par)); par.append(d)
        lev=nx
    return par
DEP=defaultdict(int)
def left(par,q,k):                                             # exact share left: an account stays if none of the accounts whose flag would undo it is flagged
    n=len(par); dep=[0]*n; D=[0]*n; top=0
    for i in range(1,n): dep[i]=dep[par[i]]+1
    for i in range(n):
        a=i
        if dep[i]<k: top+=1; continue                          # the trail reaches the careless honest account: everything it let in through account 0 goes
        for _ in range(k): a=par[a]
        D[a]+=1
    up=[0]*n; tot=0
    for i in range(n):
        up[i]=(up[par[i]]+D[par[i]]) if i else 0
        tot+=(1-q)**(top+(up[i]+1 if k==0 else up[i]))
    return tot/n
PAT=[(b,) for b in (1,2,3,5,10)]+[p for m in (2,3) for p in itertools.product((1,2,3),repeat=m)]
print('RING behind one careless vouch, exact share left for the best shape tried (pattern = how many each level lets in)')
for n in (160,1600):
    for q in (.01,.05,.10,.30):
        row=[]
        for k in (0,1,2,3):
            R={p:left(shape(n,p),q,k) for p in PAT+[(n,)]}; p=max(R,key=R.get); row.append(f'up {k}: {100*R[p]:.1f}% ({"star" if p==(n,) else p})')
        print(f'  {n} accounts, {q:.0%} found: '+' | '.join(row))
own={int(k):frozenset(v) for k,v in json.load(open(sys.argv[1]+'/owners.json')).items()}; users=defaultdict(dict); born={}
for t,s,d in sorted((int(t),s,d) for s,d,t in np.load(sys.argv[1]+'/edges.npy').tolist()):
    a,b=own.get(s),own.get(d)
    if not a or not b or a&b: continue
    born.setdefault(a,t); born.setdefault(b,t); users[b].setdefault(a,t); last=t
INF=10**9; SD={b:(sorted(u.values())[9] if len(u)>=10 else INF) for b,u in users.items()}; W={}
for b in born:
    L=[(t,i) for i,(u,t) in enumerate(users[b].items()) if SD.get(u,INF)<=t]
    if L:
        t,i=min(L)
        if sum(x<t for x in users[b].values())<10: W[b]=(list(users[b])[i],t)
def tree(par):
    k=defaultdict(list)
    for b,v in par.items(): k[v].append(b)
    return k
def below(K,roots):
    seen=set(); st=list(roots)
    while st:
        x=st.pop()
        if x not in seen: seen.add(x); st+=K.get(x,[])
    return seen
kids=tree({b:v for b,(v,t) in W.items()}); V=sorted(kids,key=lambda v:-len(kids[v])); n=len(W)
# independent routes: dom[b] = the last account that EVERY route from the accounts nobody vouched for must pass (None = there are two routes that share nobody)
ALT={b:[u for u in users[b] if SD.get(u,INF)<INF] for b in W}; nodes=list(dict.fromkeys(list(W)+[u for L in ALT.values() for u in L])); S='start'; succ=defaultdict(list)
for b in nodes:
    for u in (ALT[b] if b in W else [S]): succ[u].append(b)
order=[]; seen={S}; st=[(S,iter(succ[S]))]
while st:
    x,it=st[-1]
    for y in it:
        if y not in seen: seen.add(y); st.append((y,iter(succ[y]))); break
    else: order.append(x); st.pop()
po={x:i for i,x in enumerate(order)}; dom={S:S}; ch=True
def meet(a,b):
    while a!=b:
        while po[a]<po[b]: a=dom[a]
        while po[b]<po[a]: b=dom[b]
    return a
while ch:
    ch=False
    for b in order[::-1][1:]:
        P=[u for u in (ALT[b] if b in W else [S]) if u in dom]; d=P[0]
        for u in P[1:]: d=meet(d,u)
        if dom.get(b)!=d: dom[b]=d; ch=True
DK=tree({b:d for b,d in dom.items() if b!=S})
def his(v,t): return set()                                     # the fake has nothing below it
def wide(k,upto=None):
    def f(v,t):
        a=v
        for _ in range(k-1): a=W[a][0] if a in W else a
        K=kids if upto is None else {x:[y for y in L if W[y][1]<=t+upto] for x,L in kids.items()}
        return below(K,K.get(a,[]))-{a}
    return f
def route(k,w):                                                # undo only what hangs on the suspect vouchers alone, and was let in within w days of the fake
    def f(v,t):
        a=v
        for _ in range(k-1):
            if dom[a]==S: break
            t=W[a][1]; a=dom[a]
        return below(DK,[x for x in DK.get(a,[]) if x in W and abs(W[x][1]-t)<=w])-{a}
    return f
RULES=[('his rule',his),('up 1',wide(1)),('up 2',wide(2)),('up 3',wide(3)),('up 3, only accounts without an independent route, let in within 90 days of the fake',route(3,90))]
print(f'REAL VOUCH TREE: {n} accounts let in by {len(V)} vouchers, median {np.median([len(kids[v]) for v in V]):.0f} each, top ten {[len(kids[v]) for v in V[:10]]}; {len(born)} accounts in all')
print('ONE FOUND FAKE, let in directly by a real voucher (every real vouch once): honest accounts undone, average / median / worst')
for nm,f in RULES: L=[len(f(v,t)) for v,t in W.values()]; print(f'  {nm}: {np.mean(L):.1f} / {np.median(L):.0f} / {max(L)}')
E90=[(v,t) for v,t in W.values() if last-t>=90]
for k in (1,2): L=[len(wide(k,90)(v,t)) for v,t in E90]; print(f'  up {k}, tree as it stood 90 days after the vouch: {np.mean(L):.1f} / {np.median(L):.0f} / {max(L)}')
rng=np.random.default_rng(1); WL=list(W)
print('MISTAKES: 1% of the honest accounts in the tree are flagged: share of them undone, average of 40 draws')
for nm,f in RULES:
    z=[]
    for _ in range(40):
        hit=[WL[i] for i in np.flatnonzero(rng.random(n)<.01)]; u=below(kids,hit)
        for x in hit: u|=f(*W[x])
        z.append(len(u&set(WL))/n)
    print(f'  {nm}: {100*np.mean(z):.1f}%')
print('SABOTAGE: one fake let in by each of the ten busiest vouchers of the year before, then exposed on purpose. Vouchers frozen for 180 days. Least to most over 200 ways to break ties')
for end in (last,last-180,last-360):
    T=end-180; cnt=defaultdict(int); new=[b for b,(v,t) in W.items() if T<=t<end]; old={b for b in W if W[b][1]<T}; sh=[]; un=defaultdict(list)
    for v,t in W.values():
        if T-365<=t<T: cnt[v]+=1
    for r in range(200):
        pr={v:rng.random() for v in cnt}; fz=set(sorted(cnt,key=lambda v:(-cnt[v],pr[v]))[:10])
        sh.append(100*sum(1 for b in new if W[b][0] in fz and not any(u not in fz and max(t,SD.get(u,INF))<end for u,t in users[b].items()))/len(new))
        if r<40:
            for nm,f in RULES: un[nm].append(100*len((set().union(*[f(v,T) for v in fz])&old)-(fz if nm=='up 1' else set()))/len(old))
    print(f'  {len(new)} accounts first vouched for in the half year: shut out {min(sh):.0f} to {max(sh):.0f}% | undone, of the {len(old)} let in before: '+'; '.join(f'{nm} {min(x):.1f} to {max(x):.1f}%' for nm,x in un.items()))
print('TWO CARELESS VOUCHES, last rule: both let in one member, and the two members let in everybody else. Every fake then has two routes that share nobody, so only the found ones go (all go if both first members are found): '+' | '.join(f'{q:.0%} found: {100*(1-q)*(2+158*(1-q*q))/160:.0f}% left' for q in (.01,.05,.10,.30)))
