# Copy = big overlap with ONE earlier work. Ordinary wording = small overlaps with many. Does that separate them?
import random, re, io, contextlib
with contextlib.redirect_stdout(io.StringIO()):
    import real_fns as R
by, wd = R.by, R.wd; f4, w5 = by(4), wd(5)
rnd = random.Random(3); P = R.P
rec = rnd.sample(P['oph'], 1400) + P['noesis'] ; new = rnd.sample(P['crates'], 120)
inside = [p for p in P['oph'] if p not in set(rec)]; same = rnd.sample(inside, 120)       # same project, same topic
vocab = [w for p in P['crates'] for w in p.split() if w.isalpha()]
def edit(s, n):
    i = [0]
    def f(m): i[0] += 1; return rnd.choice(vocab) if i[0] % n == 0 else m.group(0)
    return re.sub(r"[A-Za-z0-9']+", f, s)
def stitch(k, n):                                          # k sources, equal parts, every n-th word changed
    out = ''
    for s in rnd.sample(rec, k): w = s.split(); L = max(8, 80//k); a = rnd.randrange(max(1, len(w)-L)); out += ' ' + ' '.join(w[a:a+L])
    return edit(out, n) if n else out
R4 = [f4(p) for p in rec]; S5 = set().union(*(w5(p) for p in rec))
def one(p): g = f4(p); return max(len(g & r) for r in R4)/len(g)
def new5(p): g = w5(p); return len(g-S5)/max(1, len(g))
def q(v, x): v = sorted(v); return v[min(len(v)-1, int(x*len(v)))]
rows = [('honest, other projects', new), ('honest, same project', same)]
src = rnd.sample(rec, 60)
rows += [(f'copy of one work, 1 word in {n} changed', [edit(s, n) for s in src]) for n in (20, 5, 3, 2)]
rows += [('stitched from 5 works, nothing changed', [stitch(5, 0) for _ in range(60)]), ('stitched from 5 works, 1 in 5 changed', [stitch(5, 5) for _ in range(60)])]
T = .5
print(f'{"":42}overlap with one work: middle / top 5%   flagged at {T:.0%}   new 5-word pieces')
for name, xs in rows:
    o = [one(p) for p in xs]; n5 = [new5(p) for p in xs]
    print(f'{name:42}{q(o,.5):10.0%} /{q(o,.95):5.0%} {sum(x>T for x in o)/len(o):20.0%} {sum(n5)/len(n5):18.0%}')
