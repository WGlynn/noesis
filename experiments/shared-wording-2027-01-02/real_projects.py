# Separate projects by different people. How much does a merge cost honest text, and how much does a lightly edited copy earn?
import re, random
from collections import Counter
def paras(f):
    t = open(f, encoding='utf-8', errors='replace').read().replace('\r', '')
    out = []
    for p in t.split('\n\n'):
        p = re.sub(r'`[^`]*`|\[([^\]]*)\]\([^)]*\)|[*_#>|]', lambda m: m.group(1) or ' ', p).strip()
        if 250 < len(p) < 1500 and sum(c.isalpha() or c == ' ' for c in p) > .85*len(p) and '```' not in p: out.append(p)
    return list(dict.fromkeys(out))
P = {k: paras(f'txt/{k}.md') for k in ('noesis', 'oph', 'crates')}
print({k: len(v) for k, v in P.items()})
def by(n): return lambda s: {s.lower()[i:i+n] for i in range(len(s)-n+1)}
def wd(n):
    def f(s): w = re.findall(r"[a-z0-9']+", s.lower()); return {tuple(w[i:i+n]) for i in range(len(w)-n+1)}
    return f
rnd = random.Random(1); N = 20
def edit(s, n):
    i = [0]; vocab = [w for p in P['oph'] for w in p.split() if w.isalpha()]
    def f(m): i[0] += 1; return rnd.choice(vocab) if i[0] % n == 0 else m.group(0)
    return re.sub(r"[A-Za-z0-9']+", f, s)
pairs = [(a, b) for a in P for b in P if a != b]
S = {k: rnd.sample(v, min(N, len(v))) for k, v in P.items()}
held = [p for k in P for p in P[k] if p not in S[k]]                 # other paragraphs = "ordinary wording"
def run(name, pc, common=frozenset()):
    f = lambda s: pc(s) - common
    keep = []
    for a, b in pairs:                                               # b arrives first, a merges second: a's worst case
        seen = set().union(*map(f, S[b]))
        tot = sum(len(f(p)) for p in S[a]); keep.append(100*sum(len(f(p)-seen) for p in S[a])/tot)
    cp = []
    for n in (20, 10, 5, 3):
        v = []
        for k in P:
            for p in S[k][:8]:
                c = f(edit(p, n)); v.append(100*len(c - f(p))/max(1, len(c)))
        cp.append(sum(v)/len(v))
    print(f"{name:34} honest keeps {min(keep):3.0f} to {max(keep):3.0f}% | edited copy earns, 1 word in 20/10/5/3 changed: " + ' '.join(f'{x:3.0f}%' for x in cp))
cnt = Counter(g for p in held for g in by(4)(p)); m = len(held)
for name, pc in (('4 letters (today)', by(4)), ('8 letters', by(8)), ('12 letters', by(12)), ('2 words', wd(2)), ('3 words', wd(3)), ('5 words', wd(5))): run(name, pc)
for cut in (.02, .01, .005):
    com = frozenset(g for g, c in cnt.items() if c > cut*m); run(f'4 letters, skip common ones >{cut:.1%}', by(4), com)
c8 = Counter(g for p in held for g in by(8)(p))
run('8 letters, skip any seen twice', by(8), frozenset(g for g, c in c8.items() if c >= 2))
