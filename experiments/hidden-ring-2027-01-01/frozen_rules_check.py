# Counts how many real newcomers the frozen rules flag, from the two files next to this one. No dependencies.
import csv,os
D=os.path.dirname(os.path.abspath(__file__))
P=list(csv.DictReader(open(os.path.join(D,'real_newcomers_20_signs.csv'))))
R=[[c.split() for c in r['rule'].split(' AND ')] for r in csv.DictReader(open(os.path.join(D,'frozen_rules.csv')))]
E=1e-3  # both files are rounded
ok=lambda p,c: float(p[c[0]])>=float(c[2])-E if c[1]=='>=' else float(p[c[0]])<=float(c[2])+E
flag=lambda p:any(all(ok(p,c) for c in r) for r in R)
for name,rows in (('last year (the test)',[p for p in P if p['days_before_last']=='0']),('three earlier years (rules were chosen here)',[p for p in P if p['days_before_last']!='0'])):
    k=sum(map(flag,rows)); print(f'{name}: {k} of {len(rows)} real newcomers flagged, {100*k/len(rows):.1f}%')
