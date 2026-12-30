// The node's own score over the real posts, in date order; then a late post that everybody uses.
use noesis::{value::value_v7, Cell, NoveltyOracleV0, Script, ValueOracle};
use std::collections::HashMap;
fn cell(id: u64, who: i64, parent: Option<u64>, data: Vec<u8>) -> Cell {
    let a = who.to_le_bytes().to_vec();
    Cell { id, lock: Script { code_hash: [0; 32], args: a.clone() }, type_script: Script { code_hash: [1; 32], args: a }, parent, timestamp: id, data }
}
fn main() {
    let raw = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let (mut i, mut cells) = (0, vec![]);
    while i < raw.len() {
        let u = i64::from_le_bytes(raw[i + 8..i + 16].try_into().unwrap());
        let n = u32::from_le_bytes(raw[i + 16..i + 20].try_into().unwrap()) as usize;
        cells.push(cell(cells.len() as u64 + 1, u, None, raw[i + 20..i + 20 + n].to_vec()));
        i += 20 + n;
    }
    let v = NoveltyOracleV0.cell_values(&cells, 62259);
    let n = cells.len();
    for k in 0..10 {
        let t = &v[n * k / 10..n * (k + 1) / 10];
        println!("tenth {}: zero {:.1}%  total {}", k + 1, 100.0 * t.iter().filter(|&&x| x == 0).count() as f64 / t.len() as f64, t.iter().sum::<u64>());
    }
    // the last post that scores zero, and 50 fresh posts by 50 other people building on it, each with standing
    let late = (0..n).rev().find(|&i| v[i] == 0 && cells[i].data.len() > 500).unwrap();
    let target = cells[late].id;
    let mut standing: HashMap<Vec<u8>, u64> = HashMap::new();
    let mut x = 7u64;
    for j in 0..50i64 {
        let who = 10_000_000 + j;
        let data = (0..200).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; b'!' + (x % 90) as u8 }).collect();
        cells.push(cell(n as u64 + 1 + j as u64, who, Some(target), data));
        standing.insert(who.to_le_bytes().to_vec(), 1_000_000);
    }
    let after = NoveltyOracleV0.cell_values(&cells, 62259);
    println!("late post {} ({} bytes): own score {}, users' scores {:?}..", target, cells[late].data.len(), after[late], &after[n..n + 3]);
    // value_v7 on a short chain with the same shape, so its float similarity pass stays small
    let mut short: Vec<Cell> = cells[..n].iter().rev().take(0).cloned().collect();
    short.extend(cells[..1200].iter().cloned());
    short.push(cells[late].clone());
    short.extend(cells[n..].iter().cloned());
    let own = NoveltyOracleV0.cell_values(&short, 62259)[1200];
    let v7 = value_v7(&short, &standing, 1, 0.95, 0.95, 0.85, 30, 100.0);
    println!("same post after only 1200 others: own score {own}, value_v7 with 50 users {}; a user's {:.1}", v7[1200], v7[1201]);
    let first = (0..1200).find(|&i| v[i] > 0).unwrap();
    let mut early = cells[..1200].to_vec();
    for c in &cells[n..] { let mut c = c.clone(); c.parent = Some(early[first].id); early.push(c); }
    let e7 = value_v7(&early, &standing, 1, 0.95, 0.95, 0.85, 30, 100.0);
    println!("an early post with the same 50 users: own score {}, value_v7 {:.1}", v[first], e7[first]);
}
