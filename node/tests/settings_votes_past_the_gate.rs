//! What a settings vote could do if it passed (2026-12-30). `amendment::verify_amendment` is the check
//! every settings change must pass, whoever votes (`docs/DESIGN-governance-authority-tiering.md`). It
//! bounds each number. These tests ask a different question: does an accepted change let its voters take
//! power away from others, or stop the chain? Each one takes a change the check ACCEPTS, puts it into the
//! rulebook by hand, and records what follows.
//!
//! Scope: nothing activates an amendment today and votes are not counted, so none of this is reachable
//! on a running chain. These pin gaps to close before a vote layer exists; each should flip when closed.

use noesis::amendment::{verify_amendment, Amendment, Authority, GovField};
use noesis::commit_order::Committed;
use noesis::consensus::{Validator, BPS};
use noesis::runtime::{finality, Block, Constitution, Node};
use noesis::{Cell, Script};
use std::collections::HashMap;

fn post(height: u64, who: &[u8], text: &[u8]) -> Block {
    let c = Cell {
        id: height,
        lock: Script { code_hash: [0u8; 32], args: who.to_vec() },
        type_script: Script { code_hash: [1u8; 32], args: who.to_vec() },
        parent: None,
        timestamp: height,
        data: text.to_vec(),
    };
    Block::assemble(height, &[(c, Committed { height, secret: [height as u8; 32] })])
}

/// Three contributors with ordinary English posts, then `node.finality_pom_weight()` is their voting weight.
fn chain() -> Node {
    let mut n = Node::new(1, vec![], Constitution::default());
    let posts: [(&[u8], &[u8]); 4] = [
        (b"alice", b"the quick brown fox jumps over the lazy dog near the river bank"),
        (b"bob", b"a careful note on how the river floods the lower field each spring"),
        (b"carol", b"measurements of rainfall for the lower field, taken near the river"),
        (b"alice", b"a second note on the dog, the fox and the spring floods by the bank"),
    ];
    for (i, (who, text)) in posts.iter().enumerate() {
        n.apply(&post(i as u64 + 1, who, text));
    }
    n
}

/// Contributors vote with standing only, two capital holders with stake only.
fn voters(w: &HashMap<Vec<u8>, u64>, now: u64) -> Vec<Validator> {
    let v = |id, pos, pom| Validator { id, pow: 0.0, pos, pom, last_heartbeat: now, staked_balance: pos };
    let s = |k: &[u8]| w.get(k).copied().unwrap_or(0) as f64;
    vec![v(1, 0.0, s(b"alice")), v(2, 0.0, s(b"bob")), v(3, 0.0, s(b"carol")), v(4, 900.0, 0.0), v(5, 100.0, 0.0)]
}

/// The gate must accept the change, and it must belong to the authority named.
fn accepted(c: &Constitution, field: GovField, old: u64, new: u64, who: Authority) {
    let a = Amendment::AmendParam { field, old, new };
    assert_eq!(verify_amendment(c, &a), Ok(()), "the check accepts {field:?} -> {new}");
    assert_eq!(a.authority(), Some(who));
}

fn finalizes(n: &Node, all: &[Validator], ids: &[u64]) -> bool {
    let yes: Vec<Validator> = all.iter().filter(|v| ids.contains(&v.id)).cloned().collect();
    n.checkpoint_finalizes(&yes, all)
}

#[test]
fn a_huge_vesting_window_hands_finality_to_capital_alone() {
    let mut n = chain();
    let all = voters(&n.finality_pom_weight(), n.ledger.now());
    assert!((finality::capital_share(&all) - 1.0 / 3.0).abs() < 1e-9, "before: capital holds a third");
    assert!(!finalizes(&n, &all, &[4]), "before: the big holder alone cannot finalize");

    accepted(&n.constitution, GovField::VestingW, 0, u64::MAX, Authority::Contribution);
    n.constitution.vesting_w = u64::MAX;

    let all = voters(&n.finality_pom_weight(), n.ledger.now());
    assert!((finality::capital_share(&all) - 1.0).abs() < 1e-9, "after: capital is the whole vote");
    assert!(finalizes(&n, &all, &[4]), "after: one holder with 90% of stake finalizes alone");
}

#[test]
fn a_full_threshold_lets_one_small_holder_stop_finality() {
    let mut n = chain();
    let all = voters(&n.finality_pom_weight(), n.ledger.now());
    assert!(finalizes(&n, &all, &[1, 2, 3, 4]), "before: everyone but a 10% stake holder is enough");

    let old = n.constitution.threshold_bps;
    accepted(&n.constitution, GovField::ThresholdBps, old, BPS, Authority::Stewardship);
    n.constitution.threshold_bps = BPS;
    assert!(!finalizes(&n, &all, &[1, 2, 3, 4]), "after: the 10% holder's silence stops it");
}

#[test]
fn a_one_tick_heartbeat_window_silences_contributors_and_spares_capital() {
    let mut n = chain();
    let now = n.ledger.now();
    // every heartbeat is one tick old (a voter heard from in the current tick would keep full weight)
    let all = voters(&n.finality_pom_weight(), now - 1);
    // Bob and Carol (48% of standing) say no; Alice (52%) and the 90% stake holder say yes.
    assert!(!finalizes(&n, &all, &[1, 4]), "before: 48% of standing plus 10% of stake can refuse");

    accepted(&n.constitution, GovField::Horizon, 0, 1, Authority::Stewardship);
    n.constitution.horizon = 1;
    let mix = finality::FINALITY_MIX;
    let left = |v: &Validator| noesis::consensus::effective_weight(v, mix, now, 1, n.constitution.decay_pos);
    assert_eq!(all[..3].iter().map(left).sum::<f64>(), 0.0, "after: contributors weigh zero on the 2/3 bar");
    assert!(all[3..].iter().map(left).sum::<f64>() > 0.0, "after: stake keeps its full weight there");
    assert!(finalizes(&n, &all, &[1, 4]), "after: the same refusal no longer counts");
    // What survives: the raw half-of-standing floor. Without Alice it still refuses.
    assert!(!finalizes(&n, &all, &[2, 3, 4]), "after: under half of standing still cannot finalize");
}

#[test]
fn a_lower_similarity_floor_takes_back_standing_already_earned() {
    let mut n = chain();
    let before = n.finality_pom_weight();
    let old = n.constitution.theta_sim_q16;
    accepted(&n.constitution, GovField::ThetaSimQ16, old, 0, Authority::Contribution);
    n.constitution.theta_sim_q16 = 0;
    let after = n.finality_pom_weight();
    let g = |m: &HashMap<Vec<u8>, u64>, k: &[u8]| m.get(k).copied().unwrap_or(0);
    assert!(g(&after, b"bob") < g(&before, b"bob"), "bob's old post lost its vote");
    assert_eq!(g(&after, b"carol"), 0, "carol's is gone");

    // The credit record is recomputed too, at the next block, whoever posts it.
    let pom_before = n.ledger.pom.clone();
    n.apply(&post(5, b"dave", b"zzzz qqqq unrelated words entirely, xylophone jukebox"));
    assert!(g(&n.ledger.pom, b"carol") < g(&pom_before, b"carol"), "the record of past credit changed as well");
}
