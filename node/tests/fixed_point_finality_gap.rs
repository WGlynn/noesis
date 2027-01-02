//! OPEN GAP, pinned 2027-01-02: near the bar, the on-chain finality rule can pass a vote the node refuses.
//!
//! `noesis_core::finalization::finalizes_pos_pom_fixed` rounds shares against finalizing, but its product `mul`
//! rounds the total weight down as well, which lowers the bar by a hair. With several validators who do not vote
//! the hair adds up. The node's rule (`runtime::finality::finalizes_pos_pom`) and exact fractions both refuse.
//!
//! SCOPE: the on-chain scripts are not live; the node decides finality with its own rule. Fix, not built: round the
//! products of the total up. Then invert the open-gap test.
//! ANTI-THEATER: the control shows both rules agree on the same voters once the vote is clearly short or clearly enough.
use noesis::consensus::Validator;
use noesis::runtime::finality::finalizes_pos_pom;
use noesis_core::finalization::{finalizes_pos_pom_fixed, ValidatorQ};

const BAR: u64 = 6667;

/// (stake, standing). Only the first validator votes.
fn verdicts(set: &[(u64, u64)]) -> (bool, bool) {
    let f: Vec<Validator> = (0u64..)
        .zip(set)
        .map(|(id, x)| Validator { id, pow: 0.0, pos: x.0 as f64, pom: x.1 as f64, last_heartbeat: 0, staked_balance: 0.0 })
        .collect();
    let q: Vec<ValidatorQ> = (0u64..)
        .zip(set)
        .map(|(id, x)| ValidatorQ { id, pow: 0, pos: x.0 as u128, pom: x.1 as u128, last_heartbeat: 0 })
        .collect();
    (finalizes_pos_pom(&f[..1], &f, 0, 0, false, BAR, 0), finalizes_pos_pom_fixed(&q[..1], &q, 0, 0, false, BAR))
}

/// Is `(stake share + 2 * standing share) / 3 >= 0.6667`, in whole numbers?
fn exact(set: &[(u64, u64)]) -> bool {
    let (p, q) = set.iter().fold((0u128, 0u128), |(p, q), x| (p + x.0 as u128, q + x.1 as u128));
    10_000 * (set[0].0 as u128 * q + 2 * set[0].1 as u128 * p) >= BAR as u128 * 3 * p * q
}

fn six(standing_of_the_voter: u64) -> Vec<(u64, u64)> {
    let mut set = vec![(700_000, standing_of_the_voter), (60_000, 69_990_004)];
    set.extend([(60_000, 69_990_000); 4]);
    set
}

#[test]
fn both_rules_agree_away_from_the_bar_control() {
    assert_eq!(verdicts(&six(600_000_000)), (false, false));
    assert_eq!(verdicts(&six(700_000_000)), (true, true));
}

#[test]
fn fixed_point_passes_a_vote_the_node_refuses_open_gap() {
    let set = six(650_050_003);
    assert!(!exact(&set), "exact fractions refuse");
    assert_eq!(verdicts(&set), (false, true), "node refuses, fixed point passes");
}
