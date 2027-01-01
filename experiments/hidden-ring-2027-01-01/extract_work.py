"""One pass over the crates.io record: release dates, version numbers and dependency kinds for the crates of the 529 newcomers. Run: python extract_work.py <dump> <cache> <out.json>"""
import sys,json,csv,tarfile,numpy as np
from collections import defaultdict
csv.field_size_limit(2**31-1)
own={int(k):frozenset(v) for k,v in json.load(open(sys.argv[2]+'/owners.json')).items()}; users=defaultdict(dict); born={}
for t,s,d in sorted((int(t),s,d) for s,d,t in np.load(sys.argv[2]+'/edges.npy').tolist()):
    a,b=own.get(s),own.get(d)
    if not a or not b or a&b: continue
    born.setdefault(a,t); born.setdefault(b,t); users[b].setdefault(a,t); last=t
new=[b for b in born if 90<=last-born[b]<=340 and 1<=len(users[b])<10]; idx={b:i for i,b in enumerate(new)}
want={c:idx[o] for c,o in own.items() if o in idx}; print(len(new),'newcomers,',len(want),'crates, last day',last,flush=True)
crate={}; ver={}
T=tarfile.open(sys.argv[1],'r|gz')
for m in T:
    n=m.name.split('/')[-1]
    if n not in ('crates.csv','versions.csv','dependencies.csv'): continue
    f=T.extractfile(m); r=csv.reader(l.decode('utf-8') for l in f); h={k:i for i,k in enumerate(next(r))}; print(n,list(h),flush=True)
    if n=='crates.csv':
        for x in r:
            c=int(x[h['id']])
            if c in want: crate[c]=dict(who=want[c],repo=bool(x[h['repository']]),made=x[h['created_at']])
    elif n=='versions.csv':
        for x in r:
            c=int(x[h['crate_id']])
            if c in want: ver[x[h['id']]]=dict(c=c,num=x[h['num']],at=x[h['created_at']],size=x[h['crate_size']] if 'crate_size' in h else '',yank=x[h['yanked']],kinds=[0,0,0])
    else:
        for x in r:
            v=ver.get(x[h['version_id']])
            if v: v['kinds'][int(x[h['kind']])]+=1
with open(sys.argv[3],'w',newline='') as g: json.dump(dict(last=last,new=[sorted(b) for b in new],crate=crate,ver=list(ver.values())),g)
print(len(crate),'crates',len(ver),'versions')
