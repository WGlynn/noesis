//! What if standing accrued only once someone outside your cluster built on your work?
//!
//! The question is Boardy's (2026-12-28). Today standing reads originality only, so random noise earns nearly
//! full standing. This runs the shipped originality score through the shipped, UNWIRED
//! `vesting::independent_use_gate` and compares the two. It changes no rule.
//!
//! The gate is GIVEN each identity's cluster. Nothing in Noesis can work clusters out yet, so every number here
//! assumes the clusters are right, which is the best case for the gate.
//!
//! Run: cargo run --release --example use_gate_standing
use noesis::{temporal_novelty_with_similarity_floor, vesting::independent_use_gate, Cell, Script};
use std::collections::HashMap;

const THETA: f64 = 0.95; // the default similarity floor
const POSTS: u64 = 100;
const BYTES: usize = 400;

struct Rng(u64);
impl Rng {
    fn byte(&mut self) -> u8 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as u8
    }
}

fn cell(id: u64, who: u8, parent: Option<u64>, data: Vec<u8>) -> Cell {
    Cell {
        id,
        lock: Script { code_hash: [0; 32], args: b"o".to_vec() },
        type_script: Script { code_hash: [1; 32], args: vec![who] },
        parent,
        timestamp: 0,
        data,
    }
}

/// `POSTS` posts of random bytes. `who(i)` writes post `i`; with `linked`, each post builds on the one before.
fn noise(who: impl Fn(u64) -> u8, linked: bool) -> Vec<Cell> {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    (0..POSTS)
        .map(|i| {
            let parent = if linked { i.checked_sub(1) } else { None };
            cell(i, who(i), parent, (0..BYTES).map(|_| r.byte()).collect())
        })
        .collect()
}

fn main() {
    // identity -> cluster. 1 and 2 belong to one person; 3 looks unrelated; 4 and 5 are two honest people.
    let clusters: HashMap<Vec<u8>, u64> =
        [(vec![1], 10), (vec![2], 10), (vec![3], 30), (vec![4], 40), (vec![5], 50)].into_iter().collect();
    let honest = b"the novelty oracle credits coverage that no earlier cell has said".to_vec();
    let reply = b"building on that: two cells with the same coverage share one credit".to_vec();
    let cases: Vec<(&str, Vec<Cell>)> = vec![
        ("noise, one account, nobody builds on it", noise(|_| 1, false)),
        ("noise, two accounts in one cluster, chained", noise(|i| 1 + (i % 2) as u8, true)),
        ("noise, plus ONE account that looks unrelated, chained", noise(|i| if i % 2 == 0 { 1 } else { 3 }, true)),
        ("honest sentence nobody has used yet", vec![cell(0, 4, None, honest.clone())]),
        ("honest sentence, one unrelated person built on it", vec![cell(0, 4, None, honest), cell(1, 5, Some(0), reply)]),
    ];
    println!("{:<56} {:>12} {:>12}", "", "originality", "+ use gate");
    for (name, cells) in &cases {
        let per_cell: Vec<u64> =
            temporal_novelty_with_similarity_floor(cells, THETA).iter().map(|&n| n as u64).collect();
        let gated: u64 = independent_use_gate(cells, &per_cell, &clusters).iter().sum();
        println!("{name:<56} {:>12} {gated:>12}", per_cell.iter().sum::<u64>());
    }
}
