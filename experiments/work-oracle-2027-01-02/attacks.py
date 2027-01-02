"""Attacks on "run the work on hidden tests and pay for the rise in its pass rate".

The idea is VovkaBtelege's (2027-01-02): test the work, not the person; draw the tests after the work is locked in; pay for
the state it reaches, not for the event of a fix. His program isn't posted. This is a separate, smaller version, so the
numbers differ from his. Standard library only, about a second. usage: python attacks.py
"""
import random

N = 2000  # hidden tests per round


def draw(seed, big=False):
    r = random.Random(seed)
    if big:
        return [[r.randint(-1000, 1000) for _ in range(r.randint(20, 50))] for _ in range(N)]
    return [[r.randint(-9, 9) for _ in range(r.randint(0, 14))] for _ in range(N)]


good = sorted
def buggy(v): return sorted(set(v))                                       # drops repeated numbers
def regress(v): return sorted(v) if len(set(v)) < len(v) else None        # fixes the bug, breaks everything else
def aimed(v): return sorted(v) if len(v) <= 14 and all(abs(x) <= 9 for x in v) else []  # right only where tests are drawn
def empty(v): return []


def passes(f, tests): return [f(v) == sorted(v) for v in tests]
def share(f, tests): return sum(passes(f, tests)) / len(tests)


def main():
    t = draw("hidden")
    print("pass rate on hidden tests: good %.2f  buggy %.2f  empty answer %.2f" % (share(good, t), share(buggy, t), share(empty, t)))

    print("\n1. break it and fix it again (releases: buggy, good, buggy, good, ...)")
    b, g = share(buggy, t), share(good, t)
    for rounds in (1, 10):
        rise = top = best = last = 0.0
        for now in [b, g] * rounds:
            rise += max(0, now - last); top += max(0, now - best); best = max(best, now); last = now
        print("   %2d rounds: pay every rise %.2f   pay only above the best so far %.2f" % (rounds, rise, top))

    print("\n2. a fix that breaks what worked")
    old, new, real = passes(buggy, t), passes(regress, t), passes(good, t)
    broke = lambda n: sum(o and not x for o, x in zip(old, n))
    print("   regress: paid %.2f, worked before %d, broken %d   real fix: paid %.2f, broken %d" % (share(regress, t) - b, sum(old), broke(new), g - b, broke(real)))

    print("\n3. hidden seed, public test maker")
    print("   aimed at the test maker: %.2f on hidden tests, %.2f on larger inputs   good: %.2f and %.2f"
          % (share(aimed, t), share(aimed, draw("big", True)), share(good, t), share(good, draw("big", True))))

    print("\n4. the same unchanged buggy file handed in 100 times, 200 tests each time")
    same = own = 0.0; last = share(buggy, draw("r0")[:200])
    for i in range(1, 101):
        s = draw("r%d" % i)[:200]; now = share(buggy, s); own += max(0, now - last); last = now; same += max(0, now - share(buggy, s))
    print("   old and new on the same tests: %.2f   each release on its own tests: %.2f" % (same, own))

    print("\n5. a packer that never packs (writes a 1 in front of every value)")
    unpack = lambda p: [x for c, x in zip(p[::2], p[1::2]) for _ in range(c)]
    fat = lambda v: [y for x in v for y in (1, x)]
    print("   round trip right: %.2f   size: %.1f times the original" % (sum(unpack(fat(v)) == v for v in t) / N, sum(len(fat(v)) for v in t) / sum(map(len, t))))


main()
