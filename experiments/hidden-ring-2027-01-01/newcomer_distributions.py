# Distribution of four of VovkaBtelege's signs for real newcomers, from real_newcomers_20_signs.csv (next to this file). He asked for these on 2027-01-01.
import csv,os,collections
P=list(csv.DictReader(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'real_newcomers_20_signs.csv'))))
Q=(10,25,50,75,90,95,99)
def q(v,p): v=sorted(v); k=(len(v)-1)*p/100; i=int(k); return v[i]+(v[min(i+1,len(v)-1)]-v[i])*(k-i)
for name,R in (('last year, n=%d (the TEST people)',[p for p in P if p['days_before_last']=='0']),('three earlier years, n=%d (pick thresholds here)',[p for p in P if p['days_before_last']!='0'])):
    print(name%len(R)); print(f"{'sign':12}"+''.join(f'{"p%d"%p:>9}' for p in Q)+f"{'mean':>9}{'share 0':>9}{'share 1':>9}")
    for s in ('root2','citerprov','citeragemin','in_deg'):
        v=[float(p[s]) for p in R]; print(f'{s:12}'+''.join(f'{q(v,p):9.3f}' for p in Q)+f'{sum(v)/len(v):9.3f}{100*sum(x==0 for x in v)/len(v):8.1f}%{100*sum(x>=.9999 and x<1.0001 for x in v)/len(v):8.1f}%')
    c=collections.Counter(int(float(p['in_deg'])) for p in R); print('in_deg counts: '+', '.join(f'{k}: {c[k]} ({100*c[k]/len(R):.0f}%)' for k in sorted(c))+'\n')
