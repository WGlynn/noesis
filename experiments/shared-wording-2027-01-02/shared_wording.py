# Two networks merge their records. Who loses score to shared wording, and what does splitting it do?
# A Python copy of the scoring idea in node/src/lib.rs (temporal_novelty), not the node's code.
# piece = a run of N bytes (Noesis uses 4) or N whole words. Nothing is copied between A and B.
import re, sys
from collections import defaultdict
def paras(f):
    t = open(f, encoding='utf-8').read().replace('\r', '')
    return [p for p in t.split('\n\n') if len(p.encode()) > 200 and p[0] not in '|#>']
def b4(s): b = s.encode(); return [b[i:i+4] for i in range(len(b)-3)]
def words(n): return lambda s: [tuple(w[i:i+n]) for w in [re.findall(r"[a-z0-9']+", s.lower())] for i in range(len(w)-n+1)]
def score(works, pieces, split):
    """works: (time, who, text). Returns score per person."""
    out = defaultdict(float); first = {}; holders = defaultdict(set); cnt = {}
    for t, who, s in sorted(works):
        ps = pieces(s); cnt[who] = ps
        for p in ps: holders[p].add(who); first.setdefault(p, who)
    for who, ps in cnt.items():
        out[who] = sum((1/len(holders[p]) if split else (first[p] == who)) for p in ps)
    return out
def keep(A, B, pieces, split):
    a = score(A, pieces, split); m = score(A+B, pieces, split)
    pa = sum(m[w] for _, w, _ in A)/sum(a.values())
    b = score(B, pieces, split); pb = sum(m[w] for _, w, _ in B)/sum(b.values())
    return f"A keeps {100*pa:.0f}%, B keeps {100*pb:.0f}%"
N = 7
def nets(p, q): return [(1000+10*i, f'a{i}', p[i]) for i in range(N)], [(1005+10*i, f'b{i}', q[i]) for i in range(N)]
R = sys.argv[1] if len(sys.argv) > 1 else '../../'; arch, sec = paras(R+'ARCHITECTURE.md'), paras(R+'SECURITY.md')
S = {'same document (ARCHITECTURE)': nets(arch, arch[N:]), 'same document (SECURITY)': nets(sec, sec[N:]), 'two documents': nets(arch, sec)}
for name, (A, B) in S.items():
    print('==', name)
    for lab, pc in (('4 bytes (Noesis today)', b4), ('5 words in a row', words(5))):
        print(f"  {lab}: first takes it: {keep(A,B,pc,False)} | split: {keep(A,B,pc,True)}")
# the whole-work case: same text made by two people
A, B = nets(arch, arch[N:]); B[2] = (B[2][0], 'b2', arch[3])
for lab, sp in (('first takes it', False), ('split', True)):
    m = score(A+B, b4, sp); base = score(A+[x for x in B if x[1] != 'b2'], b4, sp)
    print(f"same work by a3 and b2, {lab}: a3 {m['a3']:.0f}, b2 {m['b2']:.0f} (a3 without the twin: {base['a3']:.0f})")

w5 = words(5); tot = lambda m, pre: sum(v for k, v in m.items() if k.startswith(pre))
A, B = nets(arch, sec)
print('1. one person posts the SAME work under more names (everyone else unchanged), total for that person')
for lab, pc in (('4 bytes', b4), ('5 words', w5)):
    row = []
    for k in (1, 2, 5, 10):
        F = [(1000, f'x{i}', arch[8]) for i in range(k)]
        row.append((k, round(tot(score(A+B+F, pc, True), 'x')), round(tot(score(A+B+F, pc, False), 'x'))))
    print('  ', lab, '(names, split per phrase, first takes it):', row)
print('2. whole-work split by head: honest person + one rival with k names, all committed the same work unseen')
for k in (1, 2, 9): print(f'   rival uses {k} names: honest person gets {100/(k+1):.0f}%')
print('3. copy an existing work, changing every n-th word; share of a full new score the copy earns')
src = arch[3]
for n in (20, 10, 5, 3):
    i = [0]
    def f(m): i[0] += 1; return 'q' + m.group(0)[::-1] if i[0] % n == 0 else m.group(0)
    cp = re.sub(r"[A-Za-z0-9']+", f, src)
    r = []
    for pc in (b4, w5):
        alone = score(A[:3]+[(2000, 'c', cp)], pc, False)['c']; r.append(100*score(A+[(2000, 'c', cp)], pc, False)['c']/alone)
    print(f'   every {n}th word changed: 4 bytes {r[0]:.0f}%, 5 words {r[1]:.0f}%')
