//! OPEN GAP, pinned 2026-12-23: a ring of accounts posting meaningless text earns its own standing and
//! then pays itself, on the shipped value functions, with nobody labelled an attacker.
//!
//! `value_v7` and `value_v8` count a child's certification only if its author's standing reaches a floor.
//! The in-crate gap test for v7 hands the attacker that standing. Here every account starts at zero and
//! standing is what `pom_scores_with_oracle(NoveltyOracleV0)` gives it for the ring's own cells. One
//! short made-up-word cell is enough to clear the floor of 10 used by the crate's value tests.
//!
//! Measured (65-byte cells, one per account, each built on the previous one):
//! - each salad account earns about what an honest author earns: a chain of 3 totals 111.1 under v7 and
//!   82.7 under v8, against 106.6 and 79.8 for three honest sentences;
//! - the ring's total grows with the number of accounts: 100 accounts total 5885.9 (v7) and 2474.7 (v8);
//! - the same 100 cells with no parent links total 0, so being built upon is what pays;
//! - moving the entropy floor from 0.95 to 0.85 changes none of it (word salad has low byte entropy).
//!
//! SCOPE: v7 and v8 are not wired into consensus. The live standing path is the novelty oracle alone,
//! which already credits this text. v8 here uses the synthetic training labels of its own tests; real
//! labels could price such a lineage lower. A posting fee or bond is not modelled.
//!
//! A fix needs a signal of use that costs money to fake. When one lands these tests MUST be inverted.
//! ANTI-THEATER: if one goes RED without that fix, a value rule changed silently; find out what.
//!
//! Found while checking contribution V8 of the pre-consensus contribution graph (salad_vs_honest), which
//! named rented standing as its residual.
use noesis::{
    outcome, pom_scores_with_oracle,
    value::{value_v7, value_v8},
    Cell, NoveltyOracleV0, Script,
};

const THETA: f64 = 0.8;
const DAMP: f64 = 0.85;
const ITERS: usize = 200;
const HALF: f64 = 8.0;
const FLOOR: u64 = 10;
const THETA_Q16: u64 = 62259; // 0.95

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn cell(id: u64, who: u32, parent: Option<u64>, data: Vec<u8>) -> Cell {
    Cell {
        id,
        lock: Script {
            code_hash: [0u8; 32],
            args: b"owner".to_vec(),
        },
        type_script: Script {
            code_hash: [1u8; 32],
            args: who.to_le_bytes().to_vec(),
        },
        parent,
        timestamp: id,
        data,
    }
}

/// Made-up lowercase words of 3 to 8 letters: low byte entropy, no meaning.
fn salad(r: &mut Rng, len: usize) -> Vec<u8> {
    let mut s = Vec::new();
    while s.len() < len {
        for _ in 0..(3 + r.next() % 6) {
            s.push(b'a' + (r.next() % 26) as u8);
        }
        s.push(b' ');
    }
    s.truncate(len);
    s
}

/// `n` accounts, one 65-byte salad cell each, chained or unlinked.
fn ring(n: u64, linked: bool) -> Vec<Cell> {
    let mut r = Rng(0x9E3779B97F4A7C15);
    (0..n)
        .map(|i| {
            cell(
                i,
                i as u32,
                if linked { i.checked_sub(1) } else { None },
                salad(&mut r, 65),
            )
        })
        .collect()
}

fn honest() -> Vec<Cell> {
    [
        "the novelty oracle credits coverage that no earlier cell has said",
        "a block producer could commit a dangling parent before the rule",
        "a payment must never recreate a token that was already spent or burned",
    ]
    .iter()
    .enumerate()
    .map(|(i, t)| {
        cell(
            i as u64,
            i as u32,
            (i as u64).checked_sub(1),
            t.as_bytes().to_vec(),
        )
    })
    .collect()
}

/// The synthetic structural labels `value_v8`'s own tests train on.
fn outcome_weights() -> [f64; outcome::N_FEATS] {
    let noise = |s: u8| -> Vec<u8> { (0u8..24).map(|i| s.wrapping_add(i.wrapping_mul(53))).collect() };
    let good = vec![
        cell(100, 1, None, b"alpha-bravo-charlie".to_vec()),
        cell(101, 1, Some(100), b"delta-echo-foxtrot".to_vec()),
        cell(102, 1, Some(101), b"golf-hotel-india".to_vec()),
    ];
    let bad = vec![
        cell(110, 2, None, noise(0x10)),
        cell(111, 2, None, noise(0x80)),
        cell(112, 2, None, noise(0xC0)),
    ];
    let feats = [
        outcome::coalition_features(&good, &[0, 1, 2]),
        outcome::coalition_features(&bad, &[0, 1, 2]),
    ];
    outcome::train(&feats, &vec![(0usize, 1usize); 8], 4000, 0.3)
}

/// (v7 total, v8 total) with standing earned only from `cells` themselves.
fn totals(cells: &[Cell], entropy_theta: f64) -> (f64, f64) {
    let st = pom_scores_with_oracle(&NoveltyOracleV0, cells, THETA_Q16);
    assert!(
        st.values().all(|&s| s >= FLOOR),
        "every account clears the standing floor by itself"
    );
    let w = outcome_weights();
    let q = (entropy_theta * 65536.0) as u64;
    (
        value_v7(cells, &st, FLOOR, THETA, entropy_theta, DAMP, ITERS, HALF)
            .iter()
            .sum(),
        value_v8(cells, &st, FLOOR, &w, THETA, entropy_theta, q, DAMP, ITERS, HALF)
            .iter()
            .sum(),
    )
}

#[test]
fn salad_ring_earns_its_own_standing_and_scales_with_accounts_today_open_gap() {
    let (h7, h8) = totals(&honest(), 0.95);
    let (s7, s8) = totals(&ring(3, true), 0.95);
    let (r7, r8) = totals(&ring(100, true), 0.95);
    println!("honest 3: {h7:.1} {h8:.1} | salad 3: {s7:.1} {s8:.1} | salad 100: {r7:.1} {r8:.1}");
    assert!(
        s7 > 0.9 * h7 && s8 > 0.9 * h8,
        "three salad accounts earn about what three honest authors do"
    );
    assert!(
        r7 > 20.0 * s7 && r8 > 20.0 * s8,
        "the ring's total grows with the number of accounts"
    );
}

#[test]
fn unlinked_salad_earns_nothing_so_the_links_are_what_pays() {
    assert_eq!(totals(&ring(100, false), 0.95), (0.0, 0.0));
}

#[test]
fn lowering_the_entropy_floor_does_not_touch_the_ring_today_open_gap() {
    assert_eq!(totals(&ring(100, true), 0.95), totals(&ring(100, true), 0.85));
}
