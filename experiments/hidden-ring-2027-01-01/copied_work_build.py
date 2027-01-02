"""One pass over the crates.io record for copied_work.py: five-word runs of every description page (one run in four kept), what each page says about itself, and every release day. Run: python -I copied_work_build.py <dump> <cache> <out folder>"""
import sys,csv,re,tarfile,zlib,json,time,datetime,numpy as np
csv.field_size_limit(2**31-1); W=re.compile(rb'[a-z0-9]+'); M=[np.uint64(x) for x in (0x9E3779B97F4A7C15,0xC2B2AE3D27D4EB4F,0x165667B19E3779F9,0xD6E8FEB86659FD93,0xA0761D6478BD642F)]
SAYS=re.compile(r'\bfork|continuation|maintained|patched|temporary|drop-in|adoption')
def runs(text,cap=5000):
    w=np.fromiter(map(zlib.crc32,W.findall(text.lower().encode())[:cap]),dtype=np.uint64)
    if len(w)<5: return np.empty(0,np.uint64)
    n=len(w)-4; h=np.zeros(n,np.uint64)
    for i,m in enumerate(M): h^=(w[i:i+n]+np.uint64(i+1))*m; h=(h^(h>>np.uint64(29)))*M[(i+1)%5]
    h^=h>>np.uint64(32); return np.unique(h)
if __name__=='__main__':
    t0=time.time(); own=json.load(open(sys.argv[2]+'/owners.json')); out=sys.argv[3]; ids=[];born=[];repo=[];says=[];parts=[];vc=[];vd=[];done=0; D={}
    T=tarfile.open(sys.argv[1],'r|gz')
    for m in T:
        f=m.name.split('/')[-1]
        if f not in ('crates.csv','versions.csv'): continue
        r=csv.reader(l.decode('utf-8') for l in T.extractfile(m)); h={k:i for i,k in enumerate(next(r))}; print(f,round(time.time()-t0),'s',flush=True)
        for x in r:
            if f=='versions.csv':
                d=x[h['created_at']][:10]; vc.append(int(x[h['crate_id']])); vd.append(D.get(d) or D.setdefault(d,datetime.date.fromisoformat(d).toordinal())); continue
            c=x[h['id']]
            if c not in own: continue
            k=len(ids); ids.append(int(c)); born.append(x[h['created_at']]); repo.append(re.sub(r'^https?://(www\.)?|\.git$|/$','',x[h['repository']].lower().split('/tree/')[0].strip())); says.append(int(bool(SAYS.search((x[h['name']]+' '+x[h['description']]+' '+x[h['readme']][:1500]).lower()))))
            a=runs(x[h['readme']]); a=a[(a&np.uint64(3))==0]>>np.uint64(19)
            if len(a): parts.append(a<<np.uint64(19)|np.uint64(k))
        done+=1
        if done==2: break
    o=sorted(range(len(ids)),key=lambda i:(born[i],ids[i])); rank=np.empty(len(ids),np.uint64); rank[o]=np.arange(len(ids),dtype=np.uint64)
    A=np.concatenate(parts); del parts; A=(A>>np.uint64(19)<<np.uint64(19))|rank[(A&np.uint64(2**19-1)).astype(np.int64)]; A.sort(); np.save(out+'/runs.npy',A); np.savez(out+'/releases.npz',c=np.array(vc),d=np.array(vd))
    json.dump(dict(ids=[ids[i] for i in o],day=[datetime.date.fromisoformat(born[i][:10]).toordinal() for i in o],repo=[repo[i] for i in o],says=[says[i] for i in o]),open(out+'/crates.json','w',newline=''))
    print(len(ids),'packages',len(A),'runs kept',len(vc),'releases',round(time.time()-t0),'s')
