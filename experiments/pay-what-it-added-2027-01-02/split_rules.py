"""Attack on the two rulings of 2027-01-02: pay what work ADDED to what was there (3); one pot per discovery, split between
everybody who locked in before it was public (6). Exact arithmetic on small cases, plus numbers measured on brains.
A case: works in order of publication, v(set) = what a learner can do after that set, and for each work who had locked in before it was public.
"""
from itertools import permutations, combinations
from fractions import Fraction as F
def arrival(order,v):
    out={};have=frozenset()
    for w in order: out[w]=v(have|{w})-v(have); have|={w}
    return out
def remove(order,v):
    full=frozenset(order); return {w:v(full)-v(full-{w}) for w in order}
def shapley(works,v,base=frozenset()):
    out={w:F(0) for w in works}; n=0
    for p in permutations(works):
        n+=1; have=base
        for w in p: out[w]+=v(have|{w})-v(have); have|={w}
    return {w:x/n for w,x in out.items()}
def rounds(groups,v):
    """The combined rule: a round holds the works locked in before any of them was public. Split inside a round, later rounds get only what they add."""
    out={};base=frozenset()
    for g in groups: out.update(shapley(g,v,base)); base|=frozenset(g)
    return out
def topup(groups,v):
    """ONLY RIGHT FOR TWO WORKS: three that all need each other have no pairwise gain, so the last one gets everything. See split_many.py.
    As rounds, but a later work that only pays off TOGETHER with an earlier one is split with it. Earlier pay never falls; late copies get nothing."""
    out=rounds(groups,v); allw=[w for g in groups for w in g]; 
    for i,a in enumerate(allw):
        for b in allw[i+1:]:
            ga=next(k for k,g in enumerate(groups) if a in g); gb=next(k for k,g in enumerate(groups) if b in g)
            if ga==gb: continue
            syn=v(frozenset({a,b}))-v(frozenset({a}))-v(frozenset({b}))
            if syn>0: out[a]+=syn/2; out[b]-=syn/2
    return out
cov=lambda d:(lambda s:F(len(set().union(*[d[w] for w in s])) if s else 0))
def show(t,order,groups,v):
    print('\n'+t)
    for n,r in (('added on arrival',arrival(order,v)),('remove and see',remove(order,v)),('split over everybody',shapley(order,v)),('rounds (ruling 3+6)',rounds(groups,v)),('rounds + shared pieces',topup(groups,v))):
        print('  %-24s'%n,'  '.join('%s %.3f'%(w,float(r[w])) for w in order),'  sum %.3f of %.3f'%(float(sum(r.values())),float(v(frozenset(order)))))
a={1,2,3,4}
show('1. late copy',['orig','copy'],[['orig'],['copy']],cov({'orig':a,'copy':a}))
show('2. two honest finders, locked in before publication',['ann','bob'],[['ann','bob']],cov({'ann':a,'bob':a}))
show('3. finders who overlap by half',['ann','bob'],[['ann','bob']],cov({'ann':{1,2,3,4},'bob':{3,4,5,6}}))
m={():0,('lock',):.083,('key',):.062,('key','lock'):.521}
v18=lambda s:F(str(m[tuple(sorted(s))]))
show('4. two pieces that only work together (measured on brains, EXP-18), lock first',['lock','key'],[['lock'],['key']],v18)
show('5. same, key first',['key','lock'],[['key'],['lock']],v18)
d={'ann':a}; d.update({'bob%d'%i:a for i in range(9)}); names=list(d)
r=F(1,len(names))*4
print('\n6. bob really found it too, but locks in under 9 names: ann gets',float(r),'of 4; with one name each she gets 2.0')
print('7. ann found it alone, bob saw it after she published and posts 9 copies: ann',float(rounds([['ann'],['bob0'],['bob1']],cov(d))['ann']),'of 4, bob 0')
print('8. one author, one work cut into 4 pieces or sent whole:',float(sum(arrival(['p1','p2','p3','p4'],cov({'p%d'%i:{i} for i in range(1,5)})).values())),'against',float(arrival(['w'],cov({'w':a}))['w']))
print('\n9. toll booth: a trivial first step everybody needs (worth 0 alone), then n later works worth 1 each that need it')
for n in (1,5,20,100):
    # exact: a later work counts only if the base is there. Joint gain split in half per pair; the base collects n/2.
    if n<=5:
        ws=['base']+['w%d'%i for i in range(n)]; v=lambda s:F(len([w for w in s if w!='base'])) if 'base' in s else F(0)
        sh=shapley(ws,v); assert sh['base']==F(n,2)
    print('   n=%3d  added on arrival: first step 0, each later work 1.  split: first step %.1f, each later work 0.5'%(n,n/2))
