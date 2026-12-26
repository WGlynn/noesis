//! OPEN GAPS, pinned 2026-12-20: what the semantic (incompressibility) floor does not zero today.
//!
//! The floor (`is_incompressible_q16`, single-sourced in noesis-core and used by the value paths, the PoM
//! export and the on-chain `floored_from_counts`) zeroes a cell whose byte entropy reaches `theta` of
//! log2(min(n, 256)). Found while checking an outside contributor's sybil sim, which modelled the floor
//! as zeroing all noise-farmed standing. Measured on the shipped functions:
//! - random bytes pass in a length window: 50 of 50 samples at each length tested from 160 to 400 bytes
//!   (160, 192, 224, 256, 320, 400), 39 of 50 at 512, 0 of 50 at 640, 768, 1024 and 2048. Near n = 256,
//!   n draws from 256 symbols collide often enough that
//!   their entropy sits well below log2(n), so the ratio stays under 0.95;
//! - compressible junk (word salad) passes at every length and keeps its novelty.
//! Both matter beyond scoring: the bonded vouch in docs/DESIGN-bootstrap-admission.md bonds against an
//! invitee scoring zero novelty, which sized noise and salad avoid. Fixing the floor is a consensus
//! change (the on-chain fixtures share it) and is not designed here. When it lands these tests MUST be
//! inverted. ANTI-THEATER: if one goes RED without that fix, the floor changed silently; find out what.
use noesis::{value_fixed::semantic_floor_q16, Cell, NoveltyOracleV0, Script, ValueOracle};

/// The 0.95 default (Q16.16), as used for both the similarity and the entropy floor.
const THETA_Q16: u64 = 62259;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| (self.next() & 0xff) as u8).collect()
    }
}

fn cell(id: u64, who: &[u8], data: Vec<u8>) -> Cell {
    Cell {
        id,
        lock: Script { code_hash: [0u8; 32], args: b"owner".to_vec() },
        type_script: Script { code_hash: [1u8; 32], args: who.to_vec() },
        parent: None,
        timestamp: id,
        data,
    }
}

#[test]
fn noise_sized_near_200_bytes_passes_the_floor_today_open_gap() {
    let mut r = Rng(0xD1B54A32D192ED03);
    for _ in 0..20 {
        assert_eq!(semantic_floor_q16(1, &r.bytes(200), THETA_Q16), 1, "200-byte noise passes today");
        assert_eq!(semantic_floor_q16(1, &r.bytes(1000), THETA_Q16), 0, "1000-byte noise is floored");
    }
}

#[test]
fn compressible_word_salad_passes_the_floor_today_open_gap() {
    const WORDS: &[&str] = &["value", "chain", "mind", "proof", "cell", "block", "honest", "signal", "market",
        "novel", "work", "graph", "trust", "stake", "score", "flow", "parent", "seed", "floor", "oracle"];
    let mut r = Rng(0x9E3779B97F4A7C15);
    let mut salad = String::new();
    while salad.len() < 1000 {
        salad.push_str(WORDS[(r.next() % WORDS.len() as u64) as usize]);
        salad.push(' ');
    }
    let cells = vec![
        cell(1, b"honest", b"the novelty oracle credits coverage that no earlier cell has said".to_vec()),
        cell(2, b"honest", b"a block producer could commit a dangling parent before the rule".to_vec()),
        cell(3, b"farmer", salad.into_bytes()),
    ];
    let nov = NoveltyOracleV0.cell_values(&cells, THETA_Q16);
    let kept = semantic_floor_q16(nov[2], &cells[2].data, THETA_Q16);
    assert_eq!(kept, nov[2], "the floor leaves word salad untouched today");
    assert!(kept > nov[0].max(nov[1]), "salad out-earns each honest cell: {} vs {:?}", kept, &nov[..2]);
}

/// Repeats INSIDE one cell are paid every time, because the seen set grows only after the whole cell. One cell of
/// a single letter earns full novelty; the same bytes cut into cells earn almost nothing. Designed fix, not
/// built: `docs/DESIGN-count-once.md`. Invert this test when it lands.
#[test]
fn one_repeated_letter_earns_full_novelty_in_one_cell_today_open_gap() {
    const N: usize = 100_000;
    let whole = NoveltyOracleV0.cell_values(&[cell(1, b"farmer", vec![b'a'; N])], THETA_Q16);
    assert_eq!(whole[0], N as u64 - 3, "every 4-byte window is paid, though all of them are the same");
    let cut: Vec<Cell> = (0..200).map(|i| cell(i + 1, b"farmer", vec![b'a'; N / 200])).collect();
    let total: u64 = NoveltyOracleV0.cell_values(&cut, THETA_Q16).iter().sum();
    assert_eq!(total, (N / 200) as u64 - 3, "the same bytes in 200 cells are paid once");
}
