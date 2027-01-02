//! FIXED 2027-01-02, was an open gap: near the bar, the on-chain finality rule could pass a vote the node refuses.
//!
//! `noesis_core::finalization::finalizes_pos_pom_fixed` rounded the votes down, but it rounded the total down too,
//! which lowered the bar by a hair. With several validators who do not vote the hair added up. Now every step
//! rounds the votes down and the total up, and the mix is 1 : 2 in whole numbers instead of rounded thirds.
//!
//! What holds: the fixed-point rule never passes a vote that exact fractions refuse. What it costs: it can refuse
//! a vote that clears the bar by less than one part in ten million (sets of up to 10 validators).
//! SCOPE: the on-chain scripts are not live; the node decides finality with its own rule, in floating point.
//! ANTI-THEATER: on the code before the fix, every test here but the control fails.
use noesis::consensus::Validator;
use noesis::runtime::finality::finalizes_pos_pom;
use noesis_core::finalization::{finalizes_pos_pom_fixed, ValidatorQ};

const BAR: u64 = 6667;

/// (stake, standing, last heartbeat)
type V = (u64, u64, u64);

fn fixed(set: &[V], voters: usize, now: u64, horizon: u64, decay_pos: bool, bar: u64) -> bool {
    let q: Vec<ValidatorQ> = (0u64..)
        .zip(set)
        .map(|(id, x)| ValidatorQ { id, pow: 0, pos: x.0 as u128, pom: x.1 as u128, last_heartbeat: x.2 })
        .collect();
    finalizes_pos_pom_fixed(&q[..voters], &q, now, horizon, decay_pos, bar)
}

fn node(set: &[V], voters: usize) -> bool {
    let f: Vec<Validator> = (0u64..)
        .zip(set)
        .map(|(id, x)| Validator { id, pow: 0.0, pos: x.0 as f64, pom: x.1 as f64, last_heartbeat: x.2, staked_balance: 0.0 })
        .collect();
    finalizes_pos_pom(&f[..voters], &f, 0, 0, false, BAR, 0)
}

/// The whole rule in whole numbers: the supermajority of decayed side shares, and half of each side.
/// `bar` is in hundred-millionths. The sizes used below keep every product under 2^112.
fn exact_at(set: &[V], voters: usize, now: u64, horizon: u64, decay_pos: bool, bar: u128) -> bool {
    let h = horizon.max(1) as u128;
    let left = |x: &V| if horizon == 0 { h } else { h - (now.saturating_sub(x.2) as u128).min(h) };
    let total = |s: &[V]| s.iter().fold((0u128, 0u128), |(p, q), x| (p + x.0 as u128, q + x.1 as u128));
    let (p, q) = total(set);
    let weight = |s: &[V]| -> u128 {
        s.iter()
            .map(|x| x.0 as u128 * q.max(1) * if decay_pos { left(x) } else { h } + 2 * x.1 as u128 * p.max(1) * left(x))
            .sum()
    };
    let (w, all) = (weight(&set[..voters]), weight(set));
    let (pf, qf) = total(&set[..voters]);
    all > 0 && 100_000_000 * w >= bar * all && 2 * pf >= p && 2 * qf >= q
}

/// The same with the bar in basis points, as the rule takes it.
fn exact(set: &[V], voters: usize, now: u64, horizon: u64, decay_pos: bool, bar: u64) -> bool {
    exact_at(set, voters, now, horizon, decay_pos, bar as u128 * 10_000)
}

fn six(standing_of_the_voter: u64) -> Vec<V> {
    let mut set = vec![(700_000, standing_of_the_voter, 0), (60_000, 69_990_004, 0)];
    set.extend([(60_000, 69_990_000, 0); 4]);
    set
}

#[test]
fn both_rules_agree_away_from_the_bar_control() {
    for (standing, want) in [(600_000_000, false), (700_000_000, true)] {
        let set = six(standing);
        assert_eq!((node(&set, 1), fixed(&set, 1, 0, 0, false, BAR)), (want, want));
    }
}

#[test]
fn the_case_that_used_to_pass_is_refused() {
    let set = six(650_050_003);
    assert!(!exact(&set, 1, 0, 0, false, BAR), "exact fractions refuse");
    assert!(!node(&set, 1), "the node refuses");
    assert!(!fixed(&set, 1, 0, 0, false, BAR), "so does the fixed-point rule");
}

/// Small deterministic generator (splitmix64).
struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % n
    }
}

/// Random sets, each pushed to the edge: search for the voter standing where exact fractions flip from refuse to
/// pass, then ask the fixed-point rule on both sides of that line.
#[test]
fn near_the_bar_it_never_passes_what_exact_fractions_refuse() {
    let mut r = Rng(20_270_102);
    let (mut edges, mut clear) = (0, 0);
    for _ in 0..40_000 {
        let n = 2 + r.below(9) as usize;
        let voters = 1 + r.below(n as u64 - 1) as usize;
        let (now, horizon) = (1_000, [0, 1_000, 997][r.below(3) as usize]);
        let decay_pos = r.below(2) == 1;
        let bar = [BAR, BAR, 6875, 7500, 9000][r.below(5) as usize];
        let mut set: Vec<V> = (0..n).map(|_| (r.below(1 << 24), r.below(1 << 36), r.below(1_001))).collect();
        // Voters hold most of the stake, or no standing could reach the bar. The one we move is fresh.
        set[0] = (r.below(1 << 24) + (n as u64) * (1 << 24), 0, now);
        let at = |s: u64| {
            let mut x = set.clone();
            x[0].1 = s;
            x
        };
        let pass = |s: u64| exact(&at(s), voters, now, horizon, decay_pos, bar);
        let (mut lo, mut hi) = (0, 1 << 42);
        if pass(lo) || !pass(hi) {
            continue;
        }
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if pass(mid) { hi = mid } else { lo = mid }
        }
        edges += 1;
        for s in lo.saturating_sub(3)..=lo {
            if !pass(s) {
                assert!(!fixed(&at(s), voters, now, horizon, decay_pos, bar), "passed a refused vote: {:?}", at(s));
            }
        }
        // The cost: a vote that clears the bar by one part in ten million passes here too.
        for s in [hi, hi + hi / 10_000_000, hi + hi / 100_000 + 1] {
            if exact_at(&at(s), voters, now, horizon, decay_pos, bar as u128 * 10_000 + 10) {
                clear += 1;
                assert!(fixed(&at(s), voters, now, horizon, decay_pos, bar), "refused a clear vote: {:?}", at(s));
            }
        }
    }
    assert!(edges > 10_000, "the search found only {edges} edges");
    assert!(clear > 10_000, "only {clear} votes cleared the bar by the margin");
}

#[test]
fn when_everyone_votes_it_passes_even_at_a_bar_of_100_percent() {
    let mut r = Rng(7);
    for _ in 0..5_000 {
        let n = 1 + r.below(10) as usize;
        let set: Vec<V> = (0..n).map(|_| (1 + r.below(1 << 40), 1 + r.below(1 << 50), r.below(900))).collect();
        assert!(fixed(&set, n, 900, 1_000, r.below(2) == 1, 10_000), "{set:?}");
    }
}
