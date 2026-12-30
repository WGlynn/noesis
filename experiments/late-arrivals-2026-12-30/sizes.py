"""usage: python -I sizes.py <Posts.xml> <out.json> <piece names...>   (addendum of PLAN.md)"""
import sys, re, html, json, random, statistics as st
import xml.etree.ElementTree as ET
TH = 62259 / 65536
posts = []
for _, el in ET.iterparse(sys.argv[1]):
    if el.tag == "row" and el.get("PostTypeId") in ("1", "2"):
        t = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", el.get("Body") or ""))).strip()
        if el.get("Title"): t = el.get("Title") + " " + t
        if len(t.encode()) >= 4: posts.append((el.get("CreationDate"), int(el.get("Id")), t))
    el.clear()
posts.sort(); posts = [p[2] for p in posts]; n = len(posts)
rng = random.Random(20261230); idx = set(rng.sample(range(n), 300)); held = [posts[i] for i in sorted(idx)]
rest = [p for i, p in enumerate(posts) if i not in idx]
pool = [w for p in rest for w in p.split(" ")]  # drawn by how often it is used
def swap(p, m, r):
    w = p.split(" ")
    for i in range(r.randrange(m), len(w), m): w[i] = r.choice(pool)
    return " ".join(w)
r = random.Random(1); src = r.sample(rest, 300)
fakes = {"copy_1in10": (src, [swap(p, 10, r) for p in src]), "copy_1in5": (src, [swap(p, 5, r) for p in src]),
         "salad": (held, [" ".join(r.choice(pool) for _ in p.split(" ")) for p in held]),
         "letters": (held, ["".join(r.choice("abcdefghijklmnopqrstuvwxyz     ") for _ in p) for p in held])}
def piece(name):
    k = int(name[1:])
    if name[0] == "b": return lambda t: (lambda d: [d[i:i + k] for i in range(len(d) - k + 1)] or [d])(t.encode())
    return lambda t: (lambda w: [" ".join(w[i:i + k]) for i in range(len(w) - k + 1)] or [" ".join(w)])(re.findall(r"\w+", t.lower()))
def value(win, seen):
    s = set(win); ov = sum(x in seen for x in s)
    return 0 if ov > TH * len(s) else sum(x not in seen for x in win)
out = {}
for name in sys.argv[3:]:
    f = piece(name); seen = set(); cut = len(rest) // 10; hw = [f(p) for p in held]
    for p in rest[:cut]: seen.update(f(p))
    early = [value(w, seen) for w in hw]
    for p in rest[cut:]: seen.update(f(p))
    late = [value(w, seen) for w in hw]
    rate = lambda vals, texts: sum(vals) / sum(len(t.split(" ")) for t in texts)  # pay per word
    honest = rate(late, held)
    o = dict(honest_zero_pct=round(100 * sum(v == 0 for v in late) / 300, 1), late_total_kept=round(sum(late) / max(1, sum(early)), 3),
        late_median_kept=round(st.median([l / e for l, e in zip(late, early) if e]), 3), early_zero_pct=round(100 * sum(v == 0 for v in early) / 300, 1), honest_pay_per_word=round(honest, 4))
    for k, (_, t) in fakes.items():
        v = [value(f(x), seen) for x in t]; o[k + "_vs_honest"] = round(rate(v, t) / honest, 2) if honest else None; o[k + "_zero_pct"] = round(100 * sum(x == 0 for x in v) / 300, 1)
    # does pay just follow length? share of honest words that are "new"
    out[name] = o; print(name, o, flush=True)
with open(sys.argv[2], "wb") as g: g.write(json.dumps(out, indent=1).encode())
