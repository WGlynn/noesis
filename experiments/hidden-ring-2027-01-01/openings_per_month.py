"""If whoever lets a newcomer in may only do so a few times a month, how many honest accounts would that hit?
Question from VovkaBtelege (2027-01-01): can sudden mass vouching for empty accounts give a ring away?
Real record: crates.io, dated uses. Opener of an account = the first unrelated account with a package that uses one of its packages.
Standing stand-in: 10 or more user accounts by the end of the record. Counts each opener's busiest 30 days.
The ring is arithmetic only: 20 accounts, N fakes, one opener each, spread evenly.
Input: as hidden_ring.py.   Run: python openings_per_month.py <cache folder>"""
import collections, json, sys
import numpy as np
D=sys.argv[1]
owners={int(k):frozenset(v) for k,v in json.load(open(D+"/owners.json")).items()}
E=[(t,owners[s],owners[d]) for s,d,t in np.load(D+"/edges.npy").tolist() if owners.get(s) and owners.get(d) and not (owners[s]&owners[d])]
E.sort(key=lambda x:x[0])
users=collections.defaultdict(set); first={}
for t,a,b in E:
    users[b].add(a)
    if b not in first: first[b]=(t,a)
op=collections.defaultdict(list)
for b,(t,a) in first.items(): op[a].append(t)
est=[a for a in users if len(users[a])>=10]
def busiest(ts,w=30):
    ts=sorted(ts); j=0; m=0
    for i in range(len(ts)):
        while ts[i]-ts[j]>=w: j+=1
        m=max(m,i-j+1)
    return m
b30=np.array([busiest(op.get(a,[])) for a in est]); tot=np.array([len(op.get(a,[])) for a in est])
print(len(est),"real accounts with 10+ users;",len(first),"accounts got a first outside user")
for k in (1,2,3,5,10): print(f"opened {k}+ newcomers within some 30 days: {(b30>=k).mean()*100:.1f}% | {k}+ ever: {(tot>=k).mean()*100:.1f}%")
some=b30[b30>=1]; print("of those who ever opened anyone: 2+ in 30 days",f"{(some>=2).mean()*100:.1f}%, 3+ {(some>=3).mean()*100:.1f}%")
d=np.array([t for t,_ in first.values()]); last=d.max()
for y in (1,2,3): 
    w=(d>last-365*y)&(d<=last-365*(y-1)); print(f"year -{y}: first outside users per 30 days: {w.sum()/365*30:.0f}")
for n in (20,40,60): print(f"ring of 20, {n} fakes, one opener each: {n/20:.0f} per ring account")
