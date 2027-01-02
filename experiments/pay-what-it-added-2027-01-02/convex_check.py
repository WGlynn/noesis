"""When does the 'owed' rule of split_many.py give the plain Shapley value at every step? Claim: whenever v is convex (a work adds at least as much when more is
already there), so the order of arrival doesn't matter. Saying 'every work helps the others' is not enough. Exact arithmetic on random games.
Convex games are built as (weighted sum of sets that are all needed) plus a convex function of the number of works, which allows negative interactions too.
"""
import io,contextlib,random
from fractions import Fraction as F
from itertools import combinations
with contextlib.redirect_stdout(io.StringIO()): from split_many import shapley,owed
subs=lambda ws:[frozenset(c) for k in range(len(ws)+1) for c in combinations(ws,k)]
def convex(ws,v): return all(v(s|{i,j})-v(s|{j})>=v(s|{i})-v(s) for s in subs(ws) for i in ws for j in ws if i!=j and i not in s and j not in s)
def superadd(ws,v): return all(v(a|b)>=v(a)+v(b) for a in subs(ws) for b in subs(ws) if not a&b)
rng=random.Random(20270103); cx=cxbad=sa=sabad=0; ex=None
for _ in range(700):
    n=rng.choice((3,4)); ws=list('abcd')[:n]
    if rng.random()<.5:
        t=[(frozenset(rng.sample(ws,rng.randint(1,n))),rng.randint(1,9)) for _ in range(4)]; w=[0]+sorted(rng.randint(0,5) for _ in range(n)); cum=[sum(w[:k+1]) for k in range(n+1)]
        tab={s:F(sum(x for g,x in t if g<=s)+cum[len(s)]) for s in subs(ws)}
    else:
        tab={}
        for s in subs(ws): tab[s]=F(max([0]+[tab[s-{i}] for i in s])+(rng.randint(0,6) if s else 0))
    v=lambda s:tab[frozenset(s)]
    same=all(owed(ws[:k],v)==shapley(ws[:k],v) for k in range(1,n+1))
    if convex(ws,v): cx+=1; cxbad+=not same
    elif superadd(ws,v):
        sa+=1; sabad+=not same
        if not same and ex is None and n==3: ex=(ws,{''.join(sorted(k)):int(x) for k,x in tab.items() if k})
print('convex games: %d, rule differs from Shapley in %d'%(cx,cxbad))
print('games where joining never hurts, but not convex: %d, rule differs in %d'%(sa,sabad))
print('example:',ex[1] if ex else None)
if ex:
    v=lambda s:F(ex[1].get(''.join(sorted(s)),0)); print('  owed   ',{k:round(float(x),3) for k,x in owed(ex[0],v).items()}); print('  Shapley',{k:round(float(x),3) for k,x in shapley(ex[0],v).items()})

# Works locked in before any of them was public arrive as ONE group (one pot). Same rule, whole group at once.
def owed_groups(groups,v):
    paid={};have=[]
    for g in groups:
        new=v(frozenset(have+g))-v(frozenset(have)); have=have+g; paid.update({w:F(0) for w in g})
        if new>0:
            sh=shapley(have,v); gap={x:max(F(0),sh[x]-paid[x]) for x in have}; t=sum(gap.values())
            for x in have: paid[x]+=new*gap[x]/t
    return paid
bad=twins=N=0
for _ in range(600):
    ws=list('abcd'); tab={}
    for s in subs(ws): tab[s]=F(max([0]+[tab[s-{i}] for i in s])+(rng.randint(0,6) if s else 0))
    v=lambda s:tab[frozenset(s)]; i=rng.randint(1,3); r=owed_groups([ws[:i],ws[i:]],v); N+=1; bad+=sum(r.values())!=v(ws)
    tw=lambda s:v(frozenset('a' if x=='z' else x for x in s)); r=owed_groups([['b'],['a','z'],['c']],tw); twins+=r['a']!=r['z']
print('groups, %d random games: total wrong %d, two finders of the same thing paid differently %d'%(N,bad,twins))
print('two finders of one thing worth 1, same group:',{k:float(x) for k,x in owed_groups([['a','z']],lambda s:F(int(len(s)>0))).items()},' one group later:',{k:float(x) for k,x in owed_groups([['a'],['z']],lambda s:F(int(len(s)>0))).items()})
