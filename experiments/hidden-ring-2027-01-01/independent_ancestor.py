"""Independent Ancestor Rule (VovkaBtelege, 2027-01-01): a vouched newcomer stays on hold until an account at least 180 days old uses its work and shares no vouching ancestor, two levels up, with the voucher.
How many real newcomers find such an account within 90 days, and what does a ring need? Vouch = first user with standing (10+ users). Use = a dated dependency by an unrelated crates.io account. Count: Jarvis.
Run: python independent_ancestor.py <cache folder of openings_per_month.py>"""
import sys,json,numpy as np
from collections import defaultdict
own={int(k):frozenset(v) for k,v in json.load(open(sys.argv[1]+'/owners.json')).items()}; users=defaultdict(dict); born={}
for t,s,d in sorted((int(t),s,d) for s,d,t in np.load(sys.argv[1]+'/edges.npy').tolist()):
    a,b=own.get(s),own.get(d)
    if not a or not b or a&b: continue
    born.setdefault(a,t); born.setdefault(b,t); users[b].setdefault(a,t); last=t
INF=10**9; SD={b:(sorted(u.values())[9] if len(u)>=10 else INF) for b,u in users.items()}
def first(b,ok):
    L=[(t,i,u) for i,(u,t) in enumerate(users[b].items()) if ok(u,t)]; return (min(L)[2],min(L)[0]) if L else None
W={}
for b in born:
    x=first(b,lambda u,t:SD.get(u,INF)<=t)
    if x and sum(t<x[1] for t in users[b].values())<10: W[b]=x
def anc(x,day,depth=2):
    out={x}
    for _ in range(depth):
        if x not in W or W[x][1]>day: break
        x=W[x][0]; out.add(x)
    return out
new=[b for b in born if 90<=last-born[b]<=340 and 1<=len(users[b])<10]
A47=[(b,)+first(b,lambda u,t:SD.get(u,INF)<=last) for b in new if first(b,lambda u,t:SD.get(u,INF)<=last)]; ALL=[(b,v,t) for b,(v,t) in W.items()]
def days(b,v,T,X,read,early):          # days after the vouch until the first account that qualifies
    o=[]
    for u,t in users[b].items():
        d=max(t,T)
        if u==v or (t<T and not early): continue
        if read=='B': d=max(d,SD.get(u,INF))
        d=max(d,born[u]+X)                                     # an account that is too young counts once it is old enough
        if read=='C': d=max(d,W[u][1]) if u in W else INF         # may get its own voucher later, as B may get standing later
        if d>last or anc(u,d)&anc(v,d): continue
        o.append(d-T)
    return min(o) if o else INF
READ=(('A','his text: an account nobody vouched for counts'),('B','the account must have standing itself'),('C','the account must have a voucher itself'))
for nm,L in (("last year's newcomers with a user that has standing",A47),('  of them with 90 days of record after the vouch',[x for x in A47 if last-x[2]>=90]),('whole record, vouched for at least 90 days before the end',[x for x in ALL if last-x[2]>=90]),('whole record, at least a year before the end',[x for x in ALL if last-x[2]>=365])):
    print(f'{nm}: {len(L)}')
    for r,txt in READ:
        for early in (False,True):
            row=[f'{X} days old: {100*np.mean([days(*x,X,r,early)<=90 for x in L]):.0f}%' for X in (90,180,365)]; y=100*np.mean([days(*x,180,r,early)<=365 for x in L])
            print(f'   {r} ({txt}), {"earlier users count too" if early else "from the vouch on"}: within 90 days '+', '.join(row)+(f'; 180 days old, within a year {y:.0f}%' if 'year before' in nm else ''))
L=A47; any2=sum(any(u!=v for u in users[b]) for b,v,T in L); print(f'of the {len(L)}: {any2} have any second user at all by the end; {sum(any(u!=v and t<=T+90 for u,t in users[b].items()) for b,v,T in L)} by 90 days after the vouch')
P=[(b,v,T,u,max(t,T)) for b,v,T in ALL for u,t in users[b].items() if u!=v and t<=T+90]; print(f'what the ancestry test itself removes: of {len(P)} second users within 90 days over the whole record, {100*np.mean([bool(anc(u,d)&anc(v,d)) for b,v,T,u,d in P]):.1f}% share an ancestor with the voucher; {100*np.mean([not (u in W and W[u][1]<=d) for b,v,T,u,d in P]):.0f}% have no voucher at all')
w=[(b,v,T) for b,v,T in ALL if last-T>=90]; sec={b:min([max(t,T) for u,t in users[b].items() if u!=v],default=INF) for b,v,T in w}; no=[(b,T) for b,v,T in w if sec[b]>T+90]; got=[sec[b]-T for b,T in no if sec[b]<INF]
print(f'delay or loss: of {len(w)} accounts over the whole record, {len(no)} ({100*len(no)/len(w):.0f}%) have no second user 90 days after the vouch; {len(got)} of them get one later, half of those within {np.median(got):.0f} days of the vouch')
w=[x for x in L if last-x[2]>=90]; print(f"last year's newcomers with 90 days of record after the vouch: {len(w)}, with a second user by then, earlier ones included: {sum(any(u!=v and t<=T+90 for u,t in users[b].items()) for b,v,T in w)}")
# ---- the ring. nodes: name -> voucher; honest careless accounts h0, h1, ... have unrelated ancestors of their own
def ring(read,entries,prov,free,size=160,rounds=400,depth=2,chain=0):
    """entries: list of (careless honest account, kind, target) ; kind 'v' = lets target in, 'u' = uses target. prov: accounts on hold may vouch and confirm. free: one free account, old enough, that nobody vouched for; free='standing': it also has ten free users. chain: accounts on hold let in one another in a row below the first member."""
    par={f'h{i}':f'H{i}' for i in range(5)}; par.update({f'H{i}':f'HH{i}' for i in range(5)}); stand=set(par)|{f'HH{i}' for i in range(5)}; known=set(stand); up=set(stand); conf=defaultdict(set)
    for h,k,x in entries:
        if k=='v' and x not in par: par[x]=h; known.add(x)
        else: conf[x].add(h)
    def an(x):
        o={x}
        for _ in range(depth):
            if x not in par: break
            x=par[x]; o.add(x)
        return o
    for i in range(chain if prov else 0): par[f'c{i+1}']='a' if i==0 else f'c{i}'
    mem=[x for x in dict.fromkeys([x for _,_,x in entries]+[f'c{i+1}' for i in range(chain if prov else 0)]) if x in par]
    def ok(u,x):
        if read=='B' and u not in up and not (u=='free' and free=='standing'): return False             # inside the ring an account on hold has no standing; one that graduated gets its ten users for free
        if read=='C' and u not in par: return False
        if read!='A' and not prov and u not in up and not (read=='B' and u=='free' and free=='standing'): return False
        return not an(u)&an(par[x])
    for _ in range(rounds):
        ch=False
        for x in mem:
            if x not in up and (any(ok(h,x) for h in conf[x]) or (free and ok('free',x)) or any(m!=x and ok(m,x) for m in mem)): up.add(x); ch=True
        act=[m for m in mem if prov or m in up]                # who may vouch
        if len(mem)<size and act:
            for m in act[-3:]+act[:3]:                          # both deep and shallow vouchers
                if len(mem)<size: x=f'm{len(mem)}'; par[x]=m; mem.append(x); ch=True
        if not ch: break
    return sum(m in up for m in mem)
one=[('h0','v','a')]; two=one+[('h1','u','a')]; three=two+[('h1','v','b')]
print('RING of 160: accounts that get through')
deep=one+[('h0','u','c4')]
for r,txt in READ:
    for prov in (False,True):
        print(f'  {r}, accounts on hold {"may" if prov else "may not"} vouch and confirm: one careless vouch {ring(r,one,prov,False)}; plus one free old account {ring(r,one,prov,True)}; the free account also has ten free users, and that is enough for standing {ring(r,one,prov,"standing")}; ONE careless account, two slips (lets in the first member, later uses one four steps further down) {ring(r,deep,prov,False,chain=4)}; two careless accounts on one member {ring(r,two,prov,False)}; and the second also lets in another member {ring(r,three,prov,False)}')
