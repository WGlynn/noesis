// The node's real submit door (screen.rs, what POST /submit runs first) over the real posts, in date order.
use noesis::screen::{Reject, Screen};
fn main() {
    let raw = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let (mut i, mut posts) = (0, vec![]);
    while i < raw.len() {
        let n = u32::from_le_bytes(raw[i + 16..i + 20].try_into().unwrap()) as usize;
        posts.push(&raw[i + 20..i + 20 + n]);
        i += 20 + n;
    }
    let n = posts.len();
    // A: only posts the door lets in join the pile, as on a running node. B: every post is already on the chain.
    let (mut a, mut b) = (Screen::new(), Screen::new());
    let (mut why, mut ra, mut rb) = ([0usize; 3], vec![0usize; 10], vec![0usize; 10]);
    for (k, p) in posts.iter().enumerate() {
        let t = k * 10 / n;
        match a.check(p) {
            Ok(()) => a.record(p),
            Err(e) => {
                ra[t] += 1;
                why[match e { Reject::TooShort => 0, Reject::LowInformation => 1, Reject::Unoriginal { .. } => 2 }] += 1;
            }
        }
        if b.check(p).is_err() { rb[t] += 1 }
        b.record(p);
    }
    let size = |t: usize| (0..n).filter(|k| k * 10 / n == t).count() as f64;
    let pct = |r: &[usize]| r.iter().enumerate().map(|(t, &x)| format!("{:.1}", 100.0 * x as f64 / size(t))).collect::<Vec<_>>().join(" ");
    println!("posts {n}; let in {}; refused as too short {}, too repetitive {}, already seen {}", n - ra.iter().sum::<usize>(), why[0], why[1], why[2]);
    println!("refused % per tenth, only accepted posts on the chain: {}", pct(&ra));
    println!("refused % per tenth, every post on the chain:          {}", pct(&rb));
    println!("refused among the first 100: {}", { let mut s = Screen::new(); posts[..100].iter().filter(|p| { let r = s.check(p).is_err(); if !r { s.record(p) } r }).count() });
}
