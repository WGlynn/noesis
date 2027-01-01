"""Signs in the work itself (VovkaBtelege, 2027-01-01): release history, version jumps, dependency mix. How many real newcomers would each sign flag, and how little does a fake need to show none? Count: Jarvis.
No fake is run: a copy of a real record shows the same signs as the original. Dependencies: latest release; "more than 20" counts normal ones only. Run: python work_signs.py <work.json from extract_work.py> <cache folder of openings_per_month.py>"""
import sys,json,datetime as D,numpy as np
from collections import defaultdict
J=json.load(open(sys.argv[1])); cr=J['crate']; by=defaultdict(list)
def day(s): d=D.datetime.fromisoformat(s[:19]); return d.toordinal()+(d.hour*3600+d.minute*60+d.second)/86400      # UTC, same day count as the links
def num(s):
    try: return tuple(int(x) for x in s.split('+')[0].split('-')[0].split('.')[:3])
    except ValueError: return (0,0,0)
for v in J['ver']: by[v['c']].append((day(v['at']),num(v['num']),v['kinds']))
for L in by.values(): L.sort(key=lambda x:x[0])
acc=defaultdict(list)
for c,x in cr.items(): acc[x['who']].append(int(c))
own={int(k):frozenset(v) for k,v in json.load(open(sys.argv[2]+'/owners.json')).items()}; users=defaultdict(dict); born={}
for t,s,d in sorted((int(t),s,d) for s,d,t in np.load(sys.argv[2]+'/edges.npy').tolist()):
    a,b=own.get(s),own.get(d)
    if a and b and not a&b: born.setdefault(a,t); born.setdefault(b,t); users[b].setdefault(a,t)
SD={b for b,u in users.items() if len(u)>=10}; new=[frozenset(b) for b in J['new']]; A=list(range(len(new))); B=[i for i in A if any(u in SD for u in users[new[i]])]
def signs(rel,repo):                    # rel: one list of (day, version, [normal, build, dev]) per crate
    t=[x[0] for L in rel for x in L]; z=[L[-1][2] for L in rel]
    return [all(len(L)==1 for L in rel), max(t)-min(t)<1, max(sum(x[0]<=y[0]<x[0]+1 for y in L) for L in rel for x in L)>=5,
            any(b[1][0]-a[1][0]>=2 for L in rel for a,b in zip(L,L[1:])) or any(L[0][1][0]>=2 for L in rel), not any(k[2] for k in z), max(k[0] for k in z)>20, not repo]
NAMES=['every crate has only one release','everything published within 24 hours','5 or more releases of one crate within 24 hours','version jump of two or more majors, or a start at 2.0 or higher','no dev dependency anywhere','a crate with more than 20 normal dependencies','no repository link on any crate']
def at(i,upto):
    rel=[[x for x in by[c] if x[0]<upto] for c in acc[i]]; k=[(c,L) for c,L in zip(acc[i],rel) if L]
    return signs([L for c,L in k],any(cr[str(c)]['repo'] for c,L in k)) if k else None
F={i:at(i,10**9) for i in A}; print(f'real newcomers: {len(A)}, of them with a user that has standing: {len(B)}')
p=lambda L,f:f'{100*np.mean([f(F[i]) for i in L]):.0f}%'
for j,nm in enumerate(NAMES): print(f'  {nm}: {p(A,lambda s:s[j])} of all, {p(B,lambda s:s[j])} of the {len(B)}')
for k in (1,2,3,4): print(f'  {k} or more signs: {p(A,lambda s:sum(s)>=k)} of all, {p(B,lambda s:sum(s)>=k)} of the {len(B)}')
one=[i for i in A if sum(len(by[c]) for c in acc[i])==1]; print(f'  published only once in all: {len(one)}, of them with three or more signs: {sum(sum(F[i])>=3 for i in one)}')
for nm,f in (('on the day they first appear in the links',lambda i:born[new[i]]+1),('30 days later',lambda i:born[new[i]]+31),('90 days later',lambda i:born[new[i]]+91)):
    X=[at(i,f(i)) for i in A]; X=[x for x in X if x]; print(f'  three or more signs, judged {nm}: {100*np.mean([sum(x)>=3 for x in X]):.0f}% of {len(X)}')
clean=[i for i in A if not sum(F[i])]; R=sorted((round(max(x[0] for c in acc[i] for x in by[c])-min(x[0] for c in acc[i] for x in by[c]),2),sum(len(by[c]) for c in acc[i])) for i in clean)
print(f'no sign at all: {len(clean)}; quickest of them (days, releases): {R[:4]}; with only two releases: {sum(r==2 for d,r in R)}; days until the 160 quickest different records are all lived through: {R[159][0]:.0f}')
print('made-up records, number of signs:')
for nm,rel,repo in (('one release, no dev dependency, no repository link',[[(0,(0,1,0),[3,0,0])]],False),('the same with a repository link and one dev dependency',[[(0,(0,1,0),[3,0,1])]],True),('the same with a second release 24 hours and a minute later',[[(0,(0,1,0),[3,0,1]),(1.0007,(0,1,1),[3,0,1])]],True)): print(f'  {nm}: {sum(signs(rel,repo))}')
