"""Real crates.io accounts nobody uses that use others ("roots"): how many accounts they use and how old they are, one line per account, no names.
Question from VovkaBtelege. Reads real_0.txt written by crates_numbers.py, writes roots_out_deg_age.csv here.   Run: python roots_distribution.py <folder with real_0.txt>"""
import sys,numpy as np
with open(sys.argv[1]+'/real_0.txt') as h:
    n,m=map(int,h.readline().split()); a=np.array([h.readline().split()[2] for _ in range(n)],int); E=np.array([l.split() for l in h],int)
i=np.bincount(E[:,1],minlength=n); o=np.bincount(E[:,0],minlength=n); z=(i==0)&(o>0); O=o[z]; A=a[z]; T=len(O)
k=np.lexsort((A,O)); open('roots_out_deg_age.csv','w',newline='').write('out_deg,age_days\n'+''.join(f'{x},{y}\n' for x,y in zip(O[k],A[k])))
ob=[(1,1),(2,3),(4,7),(8,15),(16,31),(32,63),(64,10**9)]; ab=[(0,89),(90,364),(365,729),(730,1459),(1460,2919),(2920,10**9)]
print('accounts nobody uses that use others:',T,'of',n,'| in_deg 0 for all'); print('oldest',A.max(),'days | largest out_deg',O.max())
print('percent of them, out_deg down, age in days across'); print(f"{'':9}"+''.join(f"{(str(l)+'-'+str(h)) if h<10**9 else str(l)+'+':>11}" for l,h in ab)+f"{'all':>8}")
for l,h in ob: r=(O>=l)&(O<=h); print(f"{(str(l)+'-'+str(h)) if h<10**9 and h!=l else str(l)+('+' if h!=l else ''):9}"+''.join(f"{(r&(A>=x)&(A<=y)).sum()/T*100:10.1f}%" for x,y in ab)+f"{r.sum()/T*100:7.1f}%")
print(f"{'all':9}"+''.join(f"{((A>=x)&(A<=y)).sum()/T*100:10.1f}%" for x,y in ab))
print('if we demand an age of at least D days, real accounts shut out:',{d:f'{(A<d).mean()*100:.0f}%' for d in (30,90,180,365,730,1460)})
