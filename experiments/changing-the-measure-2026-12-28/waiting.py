"""Boardy (2026-12-28): assume the ring waits. If early passes are always judged again by the panel that exists when they finally
count, waiting puts the ring where every honest late joiner is, and a bigger pool only shrinks its share. Checked here:
what waiting buys, what attacking early buys, and who has to sit on the later panel for "judged again" to work.

Honest seats follow boundary.py's median for ten starters with an outside user: 10, 156, 941, 1,796 and 4,009 seats on day 0, 90,
365, 730 and 1,825. A panel is five other seats, three pass a claim, honest seats always spot junk, and a miss costs the
seat that vouched, as in platforms.py. Run: python waiting.py  (about 20 seconds, no data needed)
"""
import functools, math, random
DAYS, SEATS = (0, 90, 365, 730, 1825), (10, 156, 941, 1796, 4009)
def pool(t):
    for (a, b), (x, y) in zip(zip(DAYS, DAYS[1:]), zip(SEATS, SEATS[1:])):
        if t <= b: return x * (y / x) ** ((t - a) / (b - a))
    return SEATS[-1]
POOL = [pool(t) for t in range(731)]
@functools.lru_cache(None)
def one(m, n):
    """Chance a claim vouched by one of the ring's m seats gets three of the ring's other seats on a panel drawn from n - 1."""
    r, h = m - 1, n - m
    return sum(math.comb(r, i) * math.comb(h, 5 - i) for i in (3, 4, 5)) / math.comb(r + h, 5) if m >= 4 and r + h >= 5 else 0
def ever(m, n):
    p = 1
    while m >= 4: p *= 1 - one(m, n); m -= 1; n -= 1
    return 1 - p

print("1. A ring that earns nothing more and waits: its share of the seats, and the chance it gets any junk through before it runs out")
for m in (3, 5):
    print(f"   {m} of the first 10: " + "; ".join(f"day {t}: {m / pool(t):.2%}, {ever(m, round(pool(t))):.2g}" for t in DAYS))
print("   New accounts with standing it would need to still hold half: " + ", ".join(f"by day {t}: {pool(t) - 10:,.0f}" for t in DAYS[1:]))

def early(m, sits, pace, rnd, end=730):
    """The ring files junk from day 0, each of its seats `pace` times a day. sits: does an account that passed provisionally get a
    seat at once? Returns the ring's share of the seats on the last day, and how many junk claims passed."""
    ring, extra, due = m, 0, 0.0
    for t in range(end):
        n0 = POOL[t] - m if sits else 10 - m
        due += ring * pace
        while due >= 1 and 4 <= ring <= 9 * POOL[end]:
            due -= 1
            if rnd.random() < one(ring, ring + round(n0)):
                extra += 1; ring += sits
            else: ring -= 1
        if ring < 4: break
        if ring > 9 * POOL[end]: return ring / (ring + pool(end)), extra  # it already outnumbers everyone who will ever come
    return ring / (ring + (pool(end) - m if sits else 10 - m)), extra
def three(p): return sum(math.comb(5, i) * p**i * (1 - p)**(5 - i) for i in (3, 4, 5))
print("\n2. A ring that files junk from day one instead, and the panel that judges its passes again two years later. 1,000 runs each.")
print(f"   Honest growth to day 90 takes about one new account per seat every {90 / math.log(15.6):.0f} days, so a limit of one a month is about as tight as it can go.")
for sits, name in ((True, "accounts that passed get a seat at once"), (False, "only the first ten sit until someone is judged again")):
    print("   " + name)
    for m in (4, 5, 6):
        for pace, label in ((1, "one claim per seat a day"), (1 / 7, "one a week"), (1 / 30, "one a month")) if sits else ((1 / 7, "one a week"),):
            rnd = random.Random(7); r = [early(m, sits, pace, rnd) for _ in range(1000)]
            got = [x for x in r if x[1]]
            print(f"      {m} of 10, {label}: junk passes early in {len(got) / len(r):.0%} of runs; ring holds most seats at two years in {sum(x[0] > .5 for x in r) / len(r):.1%};"
                  f" junk that passed early passes again {sum(three(x[0]) for x in got) / max(1, len(got)):.1%}")
