"""Organic signal (VovkaBtelege, 2027-01-01): a vouch takes 1 unit of the voucher's capacity; it comes back 14 days after anybody other than the voucher uses the newcomer, and only after a year if nobody does within 60 days.
How many honest newcomers give that signal, how many honest vouches find the voucher empty, and does it slow a ring? Use = a dated dependency by an unrelated crates.io account. Count: Jarvis.
Run: python organic_signal.py <cache folder of openings_per_month.py>"""
import sys,json,numpy as np
from collections import defaultdict
own={int(k):frozenset(v) for k,v in json.load(open(sys.argv[1]+'/owners.json')).items()}; users=defaultdict(dict); born={}
for t,s,d in sorted((int(t),s,d) for s,d,t in np.load(sys.argv[1]+'/edges.npy').tolist()):
    a,b=own.get(s),own.get(d)
    if not a or not b or a&b: continue
    born.setdefault(a,t); born.setdefault(b,t); users[b].setdefault(a,t); last=t
SD={b:(sorted(u.values())[9] if len(u)>=10 else 10**9) for b,u in users.items()}
def first(b,ok):
    L=[(t,u) for u,t in users[b].items() if ok(u,t)]; return min(L,key=lambda x:x[0]) if L else None
def signal(b,v,T): x=[t for u,t in users[b].items() if u!=v]; return min(x) if x else 10**9
new=[b for b in born if 90<=last-born[b]<=340 and 1<=len(users[b])<10]; A=[(b,)+first(b,lambda u,t:SD.get(u,10**9)<=last)[::-1] for b in new if first(b,lambda u,t:SD.get(u,10**9)<=last)]
W=[(b,)+first(b,lambda u,t:SD.get(u,10**9)<=t)[::-1] for b in born if first(b,lambda u,t:SD.get(u,10**9)<=t)]; W=[x for x in W if sum(t<x[2] for t in users[x[0]].values())<10]
Z=[(b,)+first(b,lambda u,t:SD.get(u,10**9)<=t)[::-1] for b in new if first(b,lambda u,t:SD.get(u,10**9)<=t)]
def known(b,v,T,w): x=[max(t,SD.get(u,10**9)) for u,t in users[b].items() if u!=v]; return bool(x) and min(x)<=T+w
for nm,X in (("last year's newcomers, used by an account that has standing by the end",A),('  of them with 60 days of record after the vouch',[x for x in A if last-x[2]>=60]),("last year's newcomers, voucher has standing at the time",Z),('whole record, first vouch at least 60 days before the end',[x for x in W if last-x[2]>=60])):
    print(f'{nm}: {len(X)}; used by anybody else within 60 days {100*np.mean([signal(*x)<=x[2]+60 for x in X]):.0f}%, already before the vouch {100*np.mean([signal(*x)<x[2] for x in X]):.0f}% | by somebody with standing within 60 days {100*np.mean([known(*x,60) for x in X]):.0f}%')
Y=[x for x in W if last-x[2]>=365]; print(f'whole record, first vouch at least a year before the end: {len(Y)}; used by somebody else with standing within 60 days {100*np.mean([known(*x,60) for x in Y]):.0f}%, within a year {100*np.mean([known(*x,365) for x in Y]):.0f}%')
V=[x for x in sorted(W,key=lambda x:x[2]) if x[2]>last-3*365]; print(f'first vouches in the last three years: {len(V)}; share that find the voucher without capacity')
for slow,nm in ((365,'a year if no signal'),(10**9,'never if no signal')):
    o=[]
    for K in (1,2,3,5,10):
        busy=defaultdict(list); no=0
        for b,v,T in V:
            busy[v]=[x for x in busy[v] if x>T]
            if len(busy[v])>=K: no+=1; continue
            s=signal(b,v,T); busy[v].append(max(s,T)+14 if s<=T+60 else T+slow)
        o.append(f'K={K}: {100*no/len(V):.0f}%')
    print('   capacity back after '+nm+': '+'  '.join(o))
def ring(K,helper,slow=365,M=60,F=100):     # one careless vouch lets in member 0 on day 0; everybody who is in vouches whenever it has capacity; helper: ONE free account uses everybody
    cap=[[0]*K]; left=M+F-1; year=None
    for d in range(3650):
        for i in range(len(cap)):
            for k in range(K):
                if cap[i][k]<=d and left:
                    left-=1; cap[i][k]=d+(14 if helper else slow)
                    cap.append([d+1]*K)
        if d==364: year=M+F-left
        if not left: return (year or M+F),d
    return year,None
print('ring of 60 members and 100 fakes, one careless vouch: accounts in after a year, day on which all 160 are in')
for K in (1,3,10): a,b=ring(K,True),ring(K,False); print(f'   K={K}: one free account uses them all: {a[0]}, day {a[1]} | nobody gives a signal: {b[0]}, day {b[1]}')
