"""The limit that never lifts, played forward in real date order. Every counted use takes 1 unit of room from the user's account and from every account on the route back to a start. Routes: nearest start with room, never moved later.
Starts are fixed 3 years before the end of the record; then three years of real uses arrive one by one. Newcomer = first seen at most 340 days before the use, with under 10 users at that moment. Standing = 10 or more users so far.
Limits by flow from trusted starts: Raph Levien (Advogato, 2000). Vouching capacity for this problem: VovkaBtelege. Count: Jarvis.   Run: python limit_by_date.py <cache folder of openings_per_month.py>"""
import sys,json,numpy as np
from collections import defaultdict,deque
from multiprocessing import Pool
def record():
    own={int(k):frozenset(v) for k,v in json.load(open(sys.argv[1]+'/owners.json')).items()}; seen={}; link={}
    R=sorted((int(t),s,d) for s,d,t in np.load(sys.argv[1]+'/edges.npy').tolist()); num={}
    for t,s,d in R:
        a,b=own.get(s),own.get(d)
        if not a or not b or a&b: continue
        a,b=num.setdefault(a,len(num)),num.setdefault(b,len(num)); seen.setdefault(a,t); seen.setdefault(b,t); link.setdefault((a,b),t)
    return len(num),seen,sorted((t,a,b) for (a,b),t in link.items()),R[-1][0]
def play(job):
    c,free,only=job; n,seen,L,last=record(); cut=last-3*365; users=np.zeros(n,int); uses=defaultdict(list); givers=defaultdict(list)
    past=[x for x in L if x[0]<=cut]; rest=[x for x in L if x[0]>cut]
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
    room=np.full(n,c); unlimited=10**9
    if free: room[[i for i in inn if st[i]]]=unlimited
    got=[[set(),set(),0,0] for _ in range(3)]
    for t,a,b in rest:
        fresh=t-seen[b]<=340 and users[b]<10; users[b]+=1; uses[a].append(b)
        if st[a]:
            g=got[min((t-cut-1)//365,2)]; g[3]+=1; fresh and g[1].add(b)
            if (fresh or not only) and room[b]>0 and room[a]>0:
                back={a:None}; q=deque([a]); hit=None
                while q and hit is None:
                    x=q.popleft()
                    if start[x]: hit=x; break
                    for u in givers[x]:
                        if u not in back and room[u]>0: back[u]=x; q.append(u)
                if hit is not None:
                    room[b]-=1; g[2]+=1; fresh and g[0].add(b)
                    while hit is not None: room[hit]-=1; hit=back[hit]
            givers[b].append(a)
        if users[b]==10 and not st[b]:
            st[b]=True
            for x in uses[b]: givers[x].append(b)
    return job,int(start.sum()),[(len(p),len(q),u,w) for p,q,u,w in got]
if __name__=='__main__':
    J=[(c,f,o) for c in (10,50) for f,o in ((False,False),(False,True),(True,False))]
    with Pool(3) as P:
        for (c,f,o),s,g in P.imap(play,J):
            print(f'limit {c}, '+('none on accounts already in when the starts were fixed' if f else 'on everybody')+(', only newcomers served' if o else ', everybody served')+f' ({s} starts): '+' | '.join(f'year {i+1}: newcomers paid {p} of {q}, uses paid {u} of {w}' for i,(p,q,u,w) in enumerate(g)),flush=True)
