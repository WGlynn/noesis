"""Judge the work instead of the voucher: is a package's page a copy, and do copies get outside users? Use = a dated dependency by an unrelated crates.io account. Standing = 10+ users. Count: Jarvis.
Run copied_work_build.py first. Run: python -I copied_work.py <cache> <folder of the build> [<dump>, for the changed-words test]"""
import sys,os,json,datetime,numpy as np
from collections import defaultdict
sys.stdout.reconfigure(encoding='utf-8'); D=sys.argv[2]; INF=10**9
own={int(k):frozenset(v) for k,v in json.load(open(sys.argv[1]+'/owners.json')).items()}; J=json.load(open(D+'/crates.json')); ids,day,repo,says=J['ids'],np.array(J['day']),J['repo'],np.array(J['says'],bool); n=len(ids); rk={c:i for i,c in enumerate(ids)}
O=[own[c] for c in ids]; oi={}; oid=np.array([oi.setdefault(o,len(oi)) for o in O],dtype=np.int64); host=['/'.join(r.split('/')[:2]) if r.count('/')>=1 else '' for r in repo]
# ---- best earlier unrelated page for every page. Text under more than 10 accounts is common text
A=np.load(D+'/runs.npy'); R=(A&np.uint64(2**19-1)).astype(np.int32); H=A>>np.uint64(19); del A
g=(np.cumsum(np.r_[True,H[1:]!=H[:-1]])-1).astype(np.int64); first=np.flatnonzero(np.r_[True,H[1:]!=H[:-1]]); uh=H[first]; del H; nG=len(uh); k=np.unique((g<<20)|oid[R]); cnt=np.bincount(k>>20,minlength=nG); common=uh[cnt>10]
N=np.bincount(R[cnt[g]<=10],minlength=n); T=N>=25
ks=k[cnt[k>>20]<=10]; del k; fo=ks&(2**20-1); fs=np.searchsorted(ks>>20,np.arange(nG)); P=[]              # owner level first: an upper bound for any one page of that owner
ok=cnt[g]<=10; x=R[ok].astype(np.int64); gx=g[ok]
for j in range(10):
    m=cnt[gx]>j; q=fo[fs[gx[m]]+j]; z=q!=oid[x[m]]; P.append(np.unique((x[m][z]<<20)|q[z],return_counts=True))
key=np.concatenate([p[0] for p in P]); c=np.concatenate([p[1] for p in P]); u,inv=np.unique(key,return_inverse=True); c=np.bincount(inv,weights=c); up=np.zeros(n); np.maximum.at(up,u>>20,c/np.maximum(N[u>>20],1)); del P,key,inv,u,c,x,gx,ok,ks,fo
p0=np.r_[first,len(R)]; o=np.argsort(R,kind='stable'); gs=g[o]; q0=np.r_[0,np.cumsum(np.bincount(R,minlength=n))]; del g,o
best=np.zeros(n); src=np.full(n,-1); same=np.zeros(n)
for i in np.flatnonzero(T&(up>=.2)):
    L=[]
    for h in gs[q0[i]:q0[i+1]]:
        if cnt[h]<=10: a=R[p0[h]:p0[h+1]]; L.append(a[:np.searchsorted(a,i)])
    y,v=np.unique(np.concatenate(L),return_counts=True); w=np.argsort(-v,kind='stable')
    for y,v in zip(y[w].tolist(),(v[w]/N[i]).tolist()):
        if v<.05 or (src[i]>=0 and same[i]): break
        if O[i]&O[y]: continue
        if repo[i] and repo[i]==repo[y]: same[i]=max(same[i],v)
        elif src[i]<0: best[i],src[i]=v,y
print(f'{n} packages; {T.sum()} ({100*T.mean():.0f}%) have enough text to judge; no text at all: {int((np.diff(q0)==0).sum())}')
cp=lambda c:T&(best>=c)&(same<c)
for c in (.8,.5,.3): print(f'cut {100*c:.0f}%: {cp(c).sum()} copies ({100*cp(c).sum()/T.sum():.1f}%) by {len(set(oid[cp(c)].tolist()))} accounts; same repository address, left out: {(T&(same>=c)).sum()}')
# ---- use
E=[]; users=defaultdict(dict); cu=defaultdict(dict); born={}
for t,a,b in sorted((int(t),a,b) for a,b,t in np.load(sys.argv[1]+'/edges.npy').tolist()):
    p,r=own.get(a),own.get(b)
    if not p or not r or p&r: continue
    born.setdefault(p,t); born.setdefault(r,t); users[r].setdefault(p,t); cu[rk[b]].setdefault(p,t); E.append((t,p,r,rk[a],rk[b])); last=t
SD={b:(sorted(v.values())[9] if len(v)>=10 else INF) for b,v in users.items()}; old=T&(last-day>=365)
yr=np.array([datetime.date.fromordinal(int(d)).year for d in day]); cell=yr*100+np.log2(np.maximum(N,1)).astype(int); G=old&(best<.2)&(same<.2)
def within(ok):
    U=np.full(n,INF); S=np.full(n,INF)
    for t,p,r,a,b in E:
        if ok(t,a,b): U[b]=min(U[b],t); S[b]=min(S[b],t) if SD.get(p,INF)<=t else S[b]
    return U-day<=365,S-day<=365
def match(C,y):
    num=den=0
    for z in np.unique(cell[C]):
        a,b=(C&(cell==z)).sum(),G&(cell==z)
        if b.any(): num+=a*y[b].mean(); den+=a
    return 100*num/max(den,1)
rng=np.random.default_rng(1)
def span(C,y):                                       # accounts drawn again, because one account can own many copies
    d=defaultdict(list)
    for i in np.flatnonzero(C): d[oid[i]].append(y[i])
    s=np.array([(sum(v),len(v)) for v in d.values()]); b=[s[rng.integers(0,len(s),len(s))].sum(0) for _ in range(2000)]; r=[100*a/c for a,c in b]; return f'{np.percentile(r,2.5):.1f} to {np.percentile(r,97.5):.1f}%'
allu=within(lambda t,a,b:True); strict=within(lambda t,a,b:t>day[b]+7 and not (host[a] and host[a]==host[b]))
for nm,(u,s) in (('within a year of publishing',allu),('the same, without the first week and without teammates (same GitHub owner)',strict)):
    print(nm)
    for c in (.8,.5,.3):
        C=old&cp(c); print(f'   cut {100*c:.0f}%: outside user: copies {u[C].sum()} of {C.sum()} = {100*u[C].mean():.1f}% ({span(C,u)}), originals of the same year and length {match(C,u):.1f}%; user with standing: {s[C].sum()} = {100*s[C].mean():.2f}%, originals {match(C,s):.2f}%')
k=np.zeros((n,4),bool)
for b,v in cu.items():
    d=sorted(v.values())
    for j,m in enumerate((2,3,5,10)): k[b,j]=len(d)>=m and d[m-1]-day[b]<=365
C=old&cp(.8); print('   several unrelated users within a year, copies against originals: '+', '.join(f'{m}+ {100*k[C,j].mean():.1f}% / {match(C,k[:,j]):.1f}%' for j,m in enumerate((2,3,5,10))))
# ---- vouches
V={}
for b in born:
    L=[(t,i,a) for i,(a,t) in enumerate(users[b].items()) if SD.get(a,INF)<=t]
    if L and sum(t<min(L)[0] for t in users[b].values())<10: V[b]=(min(L)[2],min(L)[0])
byo=defaultdict(list); hit=defaultdict(list)
for i in range(n): byo[O[i]].append(i)
for t,p,r,a,b in E:
    if r in V and V[r]==(p,t): hit[r].append(b)
for c in (.8,.5,.3):
    q=cp(c); tx=[b for b in V if T[hit[b]].any()]; no=[b for b in tx if all(q[i] for i in hit[b] if T[i])]; ow={b:[i for i in byo[b] if day[i]<=V[b][1]] for b in V}; ac=[b for b in V if T[ow[b]].any()]; al=[b for b in ac if all(q[i] for i in ow[b] if T[i])]
    print(f'cut {100*c:.0f}%: {len(V)} vouches, {len(tx)} for work with enough text, {len(no)} of those ({100*len(no)/len(tx):.1f}%) for copies only; {len(ac)} vouched accounts can be judged, {len(al)} ({100*len(al)/len(ac):.1f}%) had nothing but copies')
# ---- a silent package that people still use
v=np.load(D+'/releases.npz'); rel=defaultdict(list); need=np.array([ids[y] for y in set(src[old&(best>=.3)].tolist()) if y>=0]); z=np.isin(v['c'],need)
for a,d in zip(v['c'][z].tolist(),v['d'][z].tolist()): rel[a].append(d)
prev=np.full(n,-1); su=np.zeros(n,int)
for i in np.flatnonzero(old&(best>=.3)):
    L=[d for d in rel[ids[src[i]]] if d<=day[i]]; prev[i]=max(L) if L else -1; su[i]=sum(t<=day[i] for t in cu[src[i]].values())
quiet=(prev>0)&(day-prev>=365); BA=((1,2),(2,5),(5,10),(10,100),(100,INF))
for nm,q in (('80% copies, where the sign was found',old&cp(.8)),('pages sharing 30 to 80%, held out',old&(best>=.3)&(best<.8)&(same<.3))):
    print(nm)
    for lab,(u,s) in (('all use',allu),('no first week, no teammates',strict)):
        a,b=q&(su>=1)&quiet,q&(su>=1)&~quiet; print(f'   {lab}: source used and silent for a year {u[a].sum()} of {a.sum()} = {100*u[a].mean():.1f}% ({span(a,u)}), originals {match(a,u):.1f}%; source used and still releasing {100*u[b].mean():.1f}% of {b.sum()} ({span(b,u)}), originals {match(b,u):.1f}%; user with standing {s[a].sum()} = {100*s[a].mean():.1f}% and {s[b].sum()} = {100*s[b].mean():.1f}%')
        num=den=0; row=[]
        for lo,hi in BA:
            w=(su>=lo)&(su<hi); x,y=a&w,b&w; row.append(f'{lo}+ users {100*u[x].mean() if x.any() else 0:.0f}% of {x.sum()} / {100*u[y].mean() if y.any() else 0:.0f}% of {y.sum()}')
            if y.any(): num+=x.sum()*u[y].mean(); den+=x.sum()
        print(f'      same number of earlier users, silent / releasing: {"; ".join(row)}. Releasing, weighted to the silent mix: {100*num/den:.1f}%, so {100*u[a].mean()/(100*num/den):.1f} times')
    for lab,w in (('page says fork, continuation or the like',says),('page says nothing of the kind',~says)):
        x=q&(su>=1)&quiet&w; print(f'   silent source, {lab}: {allu[0][x].sum()} of {x.sum()} = {100*allu[0][x].mean():.1f}% got an outside user, {allu[1][x].sum()} a user with standing')
ev=np.full(n,INF)
for t,p,r,a,b in E:
    if SD.get(p,INF)<=t: ev[b]=min(ev[b],t)
json.dump([dict(id=ids[i],src=ids[src[i]],share=round(float(best[i]),3),day=int(day[i]),first=int(ev[i])) for i in np.flatnonzero(cp(.8)&(ev<INF))],open(D+'/standing_cases.json','w',newline='')); np.savez(D+'/marks.npz',best=best,src=src,same=same,N=N,T=T,quiet=quiet,su=su)
# ---- changed words
if len(sys.argv)>3:
    sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import csv,tarfile,random; from copied_work_build import runs,W
    r0=random.Random(1); pick=r0.sample(np.flatnonzero(cp(.8)).tolist(),400); want={ids[i] for i in pick}|{ids[src[i]] for i in pick}; tx={}; Z=tarfile.open(sys.argv[3],'r|gz')
    for m in Z:
        if m.name.split('/')[-1]!='crates.csv': continue
        r=csv.reader(l.decode('utf-8') for l in Z.extractfile(m)); h={k:i for i,k in enumerate(next(r))}
        for x in r:
            if int(x[h['id']]) in want: tx[int(x[h['id']])]=x[h['readme']]
        break
    cm=set(common.tolist()); keep=lambda s:{int(v)>>19 for v in runs(s).tolist() if v&3==0}
    for p in (0,.02,.05,.1,.2):
        sh=[]
        for i in pick:
            a=keep(' '.join(('zq%d'%r0.randrange(10**9)) if r0.random()<p else w.decode() for w in W.findall(tx[ids[i]].lower().encode())))-cm; sh.append(len(a&keep(tx[ids[src[i]]]))/max(1,len(a)))
        print(f'{100*p:.0f}% of words changed, 400 copies: still caught at the cut of 80%: {100*np.mean(np.array(sh)>=.8):.0f}%, 50%: {100*np.mean(np.array(sh)>=.5):.0f}%, 30%: {100*np.mean(np.array(sh)>=.3):.0f}%')
