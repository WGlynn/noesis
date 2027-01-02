# Attack the "skip common pieces" fix: (1) list built from outside text only, (2) a record that grows.
import random, io, contextlib
from collections import Counter
with contextlib.redirect_stdout(io.StringIO()):
    import real_fns as R
P, by, wd = R.P, R.by, R.wd
bg = R.paras('txt/background_noesis.md')                 # list source for crates/oph tests: not them
rnd = random.Random(2)
def common(pc, src, cut): 
    c = Counter(g for p in src for g in pc(p)); return frozenset(g for g, n in c.items() if n > cut*len(src))
new = rnd.sample(P['crates'], 60)                        # honest newcomers, many authors
rec = rnd.sample(P['oph'], 2300)                         # the record already there
rest = [p for p in P['crates'] if p not in new]
fns = [('4 letters (today)', by(4), frozenset()),
       ('4 letters, skip common, outside list', by(4), common(by(4), bg, .005)),
       ('8 letters', by(8), frozenset()),
       ('8 letters, skip common, outside list', by(8), common(by(8), bg, .005)),
       ('12 letters', by(12), frozenset()), ('3 words', wd(3), frozenset()), ('5 words', wd(5), frozenset())]
sizes = (20, 200, 2000)
print('honest newcomers keep, by paragraphs already in the record:', sizes, '| outside list has', len(bg), 'paragraphs')
for name, pc, com in fns:
    seen = set(); out = []; i = 0
    for n in sizes:
        for p in rec[i:n]: seen |= pc(p) - com
        i = n
        tot = sum(len(pc(p)-com) for p in new); out.append(100*sum(len(pc(p)-com-seen) for p in new)/tot)
    zero = sum(1 for p in new if len(pc(p)-com-seen) < .05*max(1, len(pc(p)-com)))
    print(f"{name:38} " + '  '.join(f'{x:4.0f}%' for x in out) + f'   newcomers over 95% "seen" at 2000: {zero} of 60')
