"""Real crates.io accounts at four dates: how many others they use, how old they are, who uses newcomers. Writes real_0..3.txt here, then prints
the numbers. Input as hidden_ring.py.   Run: python crates_numbers.py <cache folder>"""
import json,sys,numpy as np,collections
D=sys.argv[1]
owners={int(k):frozenset(v) for k,v in json.load(open(D+"/owners.json")).items()}
E=[(int(t),owners[s],owners[d]) for s,d,t in np.load(D+"/edges.npy").tolist() if owners.get(s) and owners.get(d) and not (owners[s]&owners[d])]
E.sort(key=lambda x:x[0]); last=E[-1][0]; print('links',len(E),'last day',last)
for k,back in enumerate((0,365,730,1095)):
    T=last-back; ids={}; first=[]; L=set()
    for t,a,b in E:
        if t>T: break
        for x in (a,b):
            if x not in ids: ids[x]=len(ids); first.append(t)
        L.add((ids[a],ids[b]))
    n=len(ids); users=np.zeros(n,int)
    for a,b in L: users[b]+=1
    age=np.array([T-f for f in first]); new=(age>=90)&(age<=340)&(users>=1)&(users<10); est=users>=10
    print(f'snapshot -{back}: accounts {n}, links {len(L)}, established {est.sum()}, newcomers with a user {new.sum()}, with one user {(users[new]==1).mean()*100:.0f}%')
    with open(f'real_{k}.txt','w',newline='') as h:
        h.write(f'{n} {len(L)}\n')
        for i in range(n): h.write(f'{2 if new[i] else 1 if est[i] else 0} {5 if est[i] else 0} {age[i]}\n')
        for a,b in sorted(L): h.write(f'{a} {b}\n')
import numpy as np
for k in range(4):
    with open(f'real_{k}.txt') as h:
        n,m=map(int,h.readline().split()); N=np.array([h.readline().split() for _ in range(n)],float); E=np.array([l.split() for l in h],int)
    i=np.bincount(E[:,1],minlength=n); o=np.bincount(E[:,0],minlength=n); a=N[:,2]; z=(i==0)&(o>0); q=[10,25,50,75,90,99]
    print(f"snapshot {k}: accounts {n}, nobody uses them but they use others: {z.sum()} ({z.mean()*100:.0f}%)")
    print('   they use (accounts), pct 10 25 50 75 90 99:',np.percentile(o[z],q).round(0).tolist(),'| age in days:',np.percentile(a[z],q).round(0).tolist())
    u=N[:,0]==2; print('   newcomers 90-340 d with 1-9 users:',u.sum(),'users',np.percentile(i[u],q).tolist(),'| use',np.percentile(o[u],q).round(0).tolist())
    e=i>=10; print('   10+ users:',e.sum(),'| use',np.percentile(o[e],q).round(0).tolist())
    c=np.bincount(E[:,1],weights=o[E[:,0]],minlength=n)/np.maximum(i,1); print('   newcomers: how many accounts their users use on average',np.percentile(c[u],q).round(1).tolist(),f'| 10+: {(c[u]>=10).mean()*100:.0f}%, 12+: {(c[u]>=12).mean()*100:.0f}%')
