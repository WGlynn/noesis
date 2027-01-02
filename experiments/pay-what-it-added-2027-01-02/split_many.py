"""Ruling 3 with MORE than two pieces (Will, 2027-01-02: "if the number of pieces or contirbutions that only work together is more than two
we need shapley value math"). split_rules.py compared works two at a time, which is wrong from three on. Exact arithmetic, toy cases, no brains.

Three rules, works in order of publication, v(set) = what a learner can do after that set:
  pairs    what split_rules.py did: each joint gain split between two works at a time
  plain    the Shapley value over all works, recomputed from nothing at every arrival
  (Built in, not discovered: under 'owed' earlier pay can't fall and a work that adds nothing gets nothing. Every game here only grows; work that does
  harm is not covered.)
  owed     new money = only what the new work added. It goes to whoever the Shapley value says is still owed, in proportion to what is owed.
"""
from itertools import combinations
from fractions import Fraction as F
from math import factorial
import random
def shapley(ws,v):
    n=len(ws); ws=list(ws); out={}
    val={c:v(frozenset(c)) for k in range(n+1) for c in combinations(ws,k)}
    for i,w in enumerate(ws):
        rest=ws[:i]+ws[i+1:]; t=F(0)
        for k in range(n):
            wt=F(factorial(k)*factorial(n-1-k),factorial(n))
            for c in combinations(rest,k): t+=wt*(val[tuple(x for x in ws if x in c or x==w)]-val[c])
        out[w]=t
    return out
def pairs(order,v):
    out={};have=frozenset()
    for w in order: out[w]=v(have|{w})-v(have); have|={w}
    for a,b in combinations(order,2):
        s=v(frozenset({a,b}))-v(frozenset({a}))-v(frozenset({b}))
        if s>0: out[a]+=s/2; out[b]-=s/2
    return out
def owed(order,v,trace=None):
    paid={};have=[]
    for w in order:
        new=v(frozenset(have+[w]))-v(frozenset(have)); have.append(w); paid[w]=F(0)
        if new>0:
            sh=shapley(have,v); gap={x:max(F(0),sh[x]-paid[x]) for x in have}; g=sum(gap.values())
            for x in have: paid[x]+=new*gap[x]/g
        if trace is not None: trace.append(dict(paid))
    return paid
def show(t,order,v):
    print('\n'+t)
    for n,r in (('pairs',pairs(order,v)),('plain',shapley(order,v)),('owed',owed(order,v))):
        print('  %-6s'%n,'  '.join('%s %.3f'%(w,float(r[w])) for w in order),'  sum %.3f of %.3f'%(float(sum(r.values())),float(v(frozenset(order)))))
need=lambda *g:(lambda s:F(int(any(set(x)<=set(s) for x in g))))
show('1. three pieces, worth 1 only when all three are there',['a','b','c'],need('abc'))
show('2. five pieces, all needed',list('abcde'),need('abcde'))
show('3. a and b work together; later c does the same job as b',['a','b','c'],need('ab','ac'))
show('4. a late exact copy c of a, after a already paid off alone',['a','c'],need('a','c'))
show('5. two independent works',['a','b'],lambda s:F(len(s)))

print('\n6. random cases: does any earlier pay fall, does the total match, does a late copy get anything')
rng=random.Random(20270102); N=1500; fall={'plain':0,'owed':0}; total=0; copy_plain=copy_owed=0
for _ in range(N):
    n=rng.choice((3,4,5)); ws=list('abcde')[:n]
    terms=[(frozenset(rng.sample(ws,rng.randint(1,n))),rng.randint(1,9)) for _ in range(rng.randint(2,6))]
    groups=[[rng.choice(terms)[0] for _ in range(rng.randint(1,2))]+[x[0]] for x in terms]   # a gain may be reachable in more than one way
    v=lambda s:F(sum(t[1] for t,g in zip(terms,groups) if any(x<=s for x in g)))
    tr=[]; fin=owed(ws,v,tr); total+=sum(fin.values())!=v(frozenset(ws))
    fall['owed']+=any(tr[i+1][w]<tr[i][w] for i in range(n-1) for w in tr[i])
    pl=[shapley(ws[:k],v) for k in range(1,n+1)]
    fall['plain']+=any(pl[i+1][w]<pl[i][w] for i in range(n-1) for w in pl[i])
    src=rng.choice(ws); vc=lambda s:v(frozenset(src if x=='z' else x for x in s))
    copy_owed+=owed(ws+['z'],vc)['z']!=0; copy_plain+=shapley(ws+['z'],vc)['z']!=0
print('   of %d: earlier pay falls  plain %d, owed %d.  total wrong  owed %d.  copy posted last is paid  plain %d, owed %d'%(N,fall['plain'],fall['owed'],total,copy_plain,copy_owed))

print('\n7. ATTACK, cutting: a and b need each other, b is posted as k pieces that are all needed. Share of whoever cut b')
for k in (1,2,4,9):
    ws=['a']+['b%d'%i for i in range(k)]; r=owed(ws,lambda s,ws=ws:F(int(set(ws)<=set(s))))
    own=lambda s,ws=ws:F(int({'a','b'}<=set(s)))             # the cutter's pieces count as one player
    print('   k=%d  cutter %.3f  honest a %.3f   |  one share per person: honest a %.3f'%(k,float(1-r['a']),float(r['a']),float(owed(['a','b'],own)['a'])))
print('\n8. ATTACK, copies before the payoff: a is public, whoever holds b posts m copies of a first, then b')
for m in (0,1,4,9):
    ws=['a']+['a%d'%i for i in range(m)]+['b']; r=owed(ws,lambda s:F(int('b' in s and len(s)>1)))
    out=owed(['a','b'],lambda s:F(int('b' in s and len(s)>1)))
    print('   m=%d  honest a %.3f  attacker %.3f   |  copies taken out by date first: honest a %.3f'%(m,float(r['a']),float(1-r['a']),float(out['a'])))
print('\n9. price: sets a learner has to be taught, exact against 400 random orders; worst error seen on the all-needed case')
for n in (3,5,10,20):
    worst=0
    for rep in range(20):
        c=[0]*n
        for _ in range(400): c[rng.randrange(n)]+=1          # all needed: the last in a random order gets the whole gain
        worst=max(worst,max(abs(x/400-1/n) for x in c))
    print('   n=%2d  exact %9d   sampled at most %5d   worst error %.3f of the gain'%(n,2**n,400*n,worst))
