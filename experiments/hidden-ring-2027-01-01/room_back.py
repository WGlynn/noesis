"""A limit per account whose room comes back every year, with a small part kept for newcomers, played in real date order. Starts are fixed first, then real uses arrive one by one. Everybody is served as they come; nearest start with room; routes never moved and never through the account being paid.
Rule (c, n): room for c paid uses a year on every route an account is part of, and n more that only newcomers' uses can take. "free": who has no limit (old = every account that was in with standing when the starts were fixed; starts = only the starts).
n = 0 is the plain yearly limit. Settings were compared on an earlier window (starts fixed 6 years before the end of the record), then run on the last three years, which had been looked at before for other rules.
Ring: every careless vouch lets one ring member in, which takes its c + n at the start of each year, before anybody else. Aimed = by the 10 later accounts that the most newcomers depend on that year (hindsight); random = 10 later accounts.
Limits by flow from trusted starts, and room that comes back: Raph Levien (Advogato 2000, thesis draft 2004). Slow vouching capacity for this problem: VovkaBtelege. Attack by aim: found by a second program. Count: Jarvis.   Run: python room_back.py <cache folder of openings_per_month.py>"""
import sys,json,numpy as np
from collections import defaultdict,deque,Counter
from multiprocessing import Pool
NO=10**9
def boot():
    global REC; own={int(k):frozenset(v) for k,v in json.load(open(sys.argv[1]+'/owners.json')).items()}; seen={}; link={}; num={}
    for t,s,d in sorted((int(t),s,d) for s,d,t in np.load(sys.argv[1]+'/edges.npy').tolist()):
        a,b=own.get(s),own.get(d)
        if not a or not b or a&b: continue
        a,b=num.setdefault(a,len(num)),num.setdefault(b,len(num)); seen.setdefault(a,t); seen.setdefault(b,t); link.setdefault((a,b),t); last=t
    REC=len(num),seen,sorted((t,a,b) for (a,b),t in link.items()),last
def play(c,extra,back,years,free,bad=None):     # bad: for each year, the careless later accounts
    n,seen,L,last=REC; cut=last-back*365; users=np.zeros(n,int); uses=defaultdict(list); givers=defaultdict(list); past=[x for x in L if x[0]<=cut]; rest=[x for x in L if cut<x[0]<=cut+years*365]
    for t,a,b in past: users[b]+=1; uses[a].append(b)
    st=users>=10
    for t,a,b in past:
        if st[a]: givers[b].append(a)
    start=np.array([st[i] and not givers[i] for i in range(n)]); inn=set(np.flatnonzero(start).tolist()); todo=list(inn)
    while todo:
        for b in uses[(x:=todo.pop())]:
            if b not in inn:
                inn.add(b)
                if st[b]: todo.append(b)
    old=np.zeros(n,bool); old[[i for i in inn if st[i]]]=True; top=start if free=='starts' else old; now=-1
    G=[dict(new=set(),ok=set(),u=0,p=0,lu=0,lp=0,ring=0,by=defaultdict(set),late=[]) for _ in range(years)]
    def route(a,b,have):
        if have[a]<1: return None
        par={a:None}; b is None or par.setdefault(b,None); q=deque([a])
        while q:
            x=q.popleft()
            if start[x]:
                way=[]
                while x is not None: way.append(x); x=par[x]
                return way
            for u in givers[x]:
                if u not in par and have[u]>0: par[u]=x; q.append(u)
    def ring(x):
        for have,k in ((small,extra),(room,c)):
            for _ in range(k):
                w=route(x,None,have)
                if w is None: break
                G[now]['ring']+=1
                for i in w: have[i]-=1
    for t,a,b in rest:
        y=(t-cut-1)//365
        if y!=now:
            now=y; room=np.where(top,NO,c); small=np.where(top,NO,extra); G[y]['late']=np.flatnonzero(st&~old).tolist(); hit=[x for x in (bad[y] if bad else [])]
            for x in hit: st[x] and ring(x)
        fresh=t-seen[b]<=340 and users[b]<10; users[b]+=1; uses[a].append(b); g=G[y]
        if st[a]:
            g['u']+=1; g['lu']+=not old[a]; w=None
            if fresh: g['new'].add(b); g['by'][b].add(a)
            for have in ((small,room) if fresh and extra else (room,)):
                if have[b]>0 and (w:=route(a,b,have)):
                    have[b]-=1; g['p']+=1; g['lp']+=not old[a]; fresh and g['ok'].add(b)
                    for i in w: have[i]-=1
                    break
            givers[b].append(a)
        if users[b]==10 and not st[b]:
            st[b]=True
            for x in uses[b]: givers[x].append(b)
            if b in hit: ring(b)
    return G,old
def job(j):
    name,c,x,back,years,free,mode=j
    if mode is None: G,old=play(c,x,back,years,free); return j,[(len(g['ok']),len(g['new']),g['u'],g['p'],g['lu'],g['lp'],g['ring']) for g in G]
    k,seed=mode; G,old=play(c,x,back,years,free); r=np.random.default_rng(seed or 0); bad=[]
    for g in G:
        need=Counter(a for b in g['ok'] if not any(old[a] for a in g['by'][b]) for a in g['by'][b]); bad.append([a for a,_ in need.most_common(k)] if seed is None else [int(v) for v in r.choice(g['late'],min(k,len(g['late'])),replace=False)] if g['late'] else [])
    G,_=play(c,x,back,years,free,bad); return j,[(len(g['ok']),len(g['new']),g['u'],g['p'],g['lu'],g['lp'],g['ring']) for g in G]
if __name__=='__main__':
    SET=[(c,0) for c in (5,10,20,30,50)]+[(0,2),(3,2),(5,5),(10,2)]; J=[('most',NO//2,0,b,3,'old',None) for b in (6,3)]+[('rule',c,x,b,3,'old',None) for b in (6,3) for c,x in SET]+[('rule',3,2,b,3,'starts',None) for b in (6,3)]+[('long',3,2,6,6,'old',None),('longmost',NO//2,0,6,6,'old',None)]
    J+=[('ring',3,2,b,3,'old',(k,None)) for b in (6,3) for k in (1,3,10)]+[('ring',3,2,3,3,'old',(10,s)) for s in (1,2,3,4,5)]
    with Pool(6,boot) as P: O=dict(P.imap_unordered(job,J))
    pc=lambda a,b:' '.join(f'{100*x/max(y,1):3.0f}%' for x,y in zip(a,b)); col=lambda R,i:[x[i] for x in R]
    for b,nm in ((6,'earlier window'),(3,'last three years')):
        M=col(O['most',NO//2,0,b,3,'old',None],0); print(f'{nm}: newcomers with a route {M} of {col(O["most",NO//2,0,b,3,"old",None],1)}')
        for c,x in SET:
            R=O['rule',c,x,b,3,'old',None]; print(f'  c={c:2} n={x}: newcomers with a route paid {pc(col(R,0),M)} | all uses paid {pc(col(R,3),col(R,2))} | uses by later accounts paid {pc(col(R,5),col(R,4))} | 10 careless vouches take at most '+' '.join(f'{100*10*(c+x)/(10*(c+x)+p):3.0f}%' for p in col(R,3)))
        R=O['rule',3,2,b,3,'starts',None]; print(f'  c= 3 n=2, only the starts have no limit: newcomers {pc(col(R,0),M)} | all uses paid {pc(col(R,3),col(R,2))}')
        for k in (1,3,10): R=O['ring',3,2,b,3,'old',(k,None)]; print(f'  c= 3 n=2, ring in the run, {k:2} careless vouches, aimed: newcomers {pc(col(R,0),M)} | ring takes {col(R,6)}')
        if b==3: Q=[O['ring',3,2,3,3,'old',(10,s)] for s in (1,2,3,4,5)]; print('  c= 3 n=2, ring in the run, 10 careless vouches by random later accounts, 5 draws: newcomers '+' '.join(f'{100*np.mean([q[y][0] for q in Q])/M[y]:3.0f}%' for y in range(3)))
    R=O['long',3,2,6,6,'old',None]; M=O['longmost',NO//2,0,6,6,'old',None]; print(f'c=3 n=2 played for six years: newcomers {pc(col(R,0),col(M,0))} | all uses paid {pc(col(R,3),col(R,2))} | uses that have a route {pc(col(M,3),col(M,2))}')
