//! OPEN GAP, pinned 2026-12-24: the double-vote guard sees one epoch at a time. The same voters can finalize
//! checkpoint A in one epoch and a rival B in the next, and nobody is reported.
//!
//! `runtime::finality::epoch_equivocators` flags a voter who supports two proposals in the SAME epoch, and
//! `Node::checkpoint_finalizes_guarded` drops that weight before counting. Support for a rival one epoch later is
//! not an offence under any rule here, so a penalty for double voting could be avoided by waiting an epoch.
//!
//! SCOPE: the finality rule takes checkpoint ids and does not know which checkpoints descend from which; the caller
//! must. An honest node that saw A final should refuse B. The gap is that the voters who made both final are not
//! identified, so they cannot be held to account.
//!
//! A fix (designed, not built) needs votes that name their source checkpoint, an offence that spans epochs, and
//! two-step finality, as in Casper FFG (arXiv:1710.09437). When it lands, invert the open-gap test.
//! ANTI-THEATER: the same-epoch test is the control. It shows the guard does catch these same votes in one epoch.
use noesis::consensus::Validator;
use noesis::runtime::{Constitution, Node};

const A: u64 = 100;
const RIVAL_B: u64 = 200;

/// Four equal validators; the first three (3/4 of the weight) do all the voting.
fn scenario() -> (Node, Vec<Validator>, Vec<Validator>) {
    let all: Vec<Validator> = (0..4)
        .map(|id| Validator { id, pow: 0.0, pos: 1.0, pom: 1.0, last_heartbeat: 0, staked_balance: 1000.0 })
        .collect();
    let voters = all[..3].to_vec();
    (Node::new(0, all.clone(), Constitution::default()), voters, all)
}

fn ballots(proposal: u64) -> Vec<(u64, u64)> {
    (0..3).map(|id| (id, proposal)).collect()
}

#[test]
fn rivals_in_one_epoch_are_caught_control() {
    let (node, voters, all) = scenario();
    let both = [ballots(A), ballots(RIVAL_B)].concat();
    assert_eq!(node.checkpoint_finalizes_guarded(&voters, &all, &both), (false, vec![0, 1, 2]));
}

#[test]
fn rivals_in_consecutive_epochs_both_finalize_unreported_today_open_gap() {
    let (node, voters, all) = scenario();
    assert_eq!(node.checkpoint_finalizes_guarded(&voters, &all, &ballots(A)), (true, vec![]), "epoch 1");
    assert_eq!(node.checkpoint_finalizes_guarded(&voters, &all, &ballots(RIVAL_B)), (true, vec![]), "epoch 2");
}
