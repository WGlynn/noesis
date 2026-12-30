"""Late-arrivals test. Plan: PLAN.md (written before the download).
usage: python -I late.py <Posts.xml> <out.json>"""
import sys, re, html, json, random, statistics as st, time
import xml.etree.ElementTree as ET
T0 = time.time()
TH = 62259 / 65536
posts = []
for _, el in ET.iterparse(sys.argv[1]):
    if el.tag == "row" and el.get("PostTypeId") in ("1", "2"):
        t = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", el.get("Body") or ""))).strip()
        if el.get("Title"): t = el.get("Title") + " " + t
        if len(t.encode()) >= 4:
            posts.append((el.get("CreationDate"), int(el.get("Id")), el.get("OwnerUserId"), int(el.get("Score")), t.encode()))
    el.clear()
posts.sort()
n = len(posts)
pieces4 = lambda d: [d[i:i + 4] for i in range(len(d) - 3)]
def words5(d):
    w = re.findall(rb"\w+", d.lower())
    return [hash(tuple(w[i:i + 5])) for i in range(len(w) - 4)] or [hash(tuple(w))]
def value(win, seen):
    s = set(win); ov = sum(1 for x in s if x in seen)
    return 0 if ov > TH * len(s) else sum(1 for x in win if x not in seen)
def run(order, piece):
    seen = set(); out = []
    for p in order:
        w = piece(p[4]); out.append(value(w, seen)); seen.update(w)
    return out, len(seen)
def tenths(order, vals):
    rows = []
    for k in range(10):
        a, b = n * k // 10, n * (k + 1) // 10; v = vals[a:b]; ch = sum(len(p[4]) for p in order[a:b])
        rows.append(dict(tenth=k + 1, first=order[a][0][:10], zero_pct=round(100 * sum(x == 0 for x in v) / len(v), 1),
            median=st.median(v), per_1000_chars=round(1000 * sum(v) / ch, 2), share_of_all_pct=round(100 * sum(v) / sum(vals), 2),
            median_len=st.median(len(p[4]) for p in order[a:b]), mean_site_votes=round(st.mean(p[3] for p in order[a:b]), 2)))
    return rows
def same_post(piece, name):
    rng = random.Random(20261230); idx = set(rng.sample(range(n), 300)); sample = [posts[i] for i in sorted(idx)]
    rest = [p for i, p in enumerate(posts) if i not in idx]; marks = {max(1, len(rest) * q // 100): q for q in (1, 10, 50, 100)}
    seen = set(); at = {}; sw = [piece(p[4]) for p in sample]
    for i, p in enumerate(rest, 1):
        seen.update(piece(p[4]))
        if i in marks: at[marks[i]] = [value(w, seen) for w in sw]
    base = at[10]; kept = [l / b for l, b in zip(at[100], base) if b > 0]
    return dict(piece=name, medians={q: st.median(v) for q, v in at.items()}, zero_pct={q: round(100 * sum(x == 0 for x in v) / 300, 1) for q, v in at.items()},
        totals={q: sum(v) for q, v in at.items()}, posts_scoring_at_10pct=len(kept), median_kept=round(st.median(kept), 4), mean_kept=round(st.mean(kept), 4),
        total_kept=round(sum(at[100]) / sum(base), 4), over_a_third=sum(k > 1 / 3 for k in kept), over_80pct=sum(k >= .8 for k in kept))
v4, n4 = run(posts, pieces4)
shuf = posts[:]; random.Random(7).shuffle(shuf); vs, _ = run(shuf, pieces4)
first = {}; tot = {}; cnt = {}
for i, (p, v) in enumerate(zip(posts, v4)):
    if p[2] is None: continue
    first.setdefault(p[2], i); tot[p[2]] = tot.get(p[2], 0) + v; cnt[p[2]] = cnt.get(p[2], 0) + 1
groups = {}
for k in range(10):
    g = [u for u, i in first.items() if n * k // 10 <= i < n * (k + 1) // 10]
    groups[k + 1] = dict(people=len(g), posts=sum(cnt[u] for u in g), standing_pct=round(100 * sum(tot[u] for u in g) / sum(tot.values()), 2),
        per_post=round(sum(tot[u] for u in g) / max(1, sum(cnt[u] for u in g)), 2), zero_people_pct=round(100 * sum(tot[u] == 0 for u in g) / max(1, len(g)), 1))
v5, n5 = run(posts, words5)
out = dict(posts=n, people=len(first), no_author=sum(p[2] is None for p in posts), chars=sum(len(p[4]) for p in posts), first=posts[0][0], last=posts[-1][0],
    distinct_pieces=n4, date_order=tenths(posts, v4), shuffled=tenths(shuf, vs), people_by_first_post=groups,
    same_post_today=same_post(pieces4, "4 bytes (today)"), exploratory_words=dict(tenths=tenths(posts, v5), same_post=same_post(words5, "5 words"), distinct=n5), seconds=round(time.time() - T0))
with open(sys.argv[2], "wb") as f: f.write(json.dumps(out, indent=1).encode())
print({k: out[k] for k in ("posts", "people", "no_author", "chars", "first", "last", "distinct_pieces", "seconds")})
for name in ("date_order", "shuffled"):
    print(name); [print("  ", r) for r in out[name]]
print("people by first post"); [print("  ", k, g) for k, g in groups.items()]
print(out["same_post_today"]); print("EXPLORATORY"); [print("  ", r) for r in out["exploratory_words"]["tenths"]]; print(out["exploratory_words"]["same_post"])
