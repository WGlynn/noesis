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
