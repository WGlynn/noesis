//! fingerprint — what a block says about the rules it was made under and the results it builds on.
//!
//! Before this, a block named its chain and its mining target and nothing else, so two nodes that shared
//! every block could hold different scores without either noticing: a node with the similarity floor set
//! to 0 took the same six blocks and gave two of three authors nothing. A block now carries two hashes,
//! both bound by [`header_digest`](crate::runtime::header_digest) and checked by
//! [`validate_block`](crate::runtime::validate_block) when [`Constitution::fingerprints`] is on:
//!
//! * [`rules_hash`]: every setting that decides which blocks are valid or what they are worth. A node on
//!   other settings refuses the first block it sees.
//! * [`state_hash`]: the results (scores, balances, supply, finality weight) of the chain BEFORE the
//!   block. A node whose software computes a different answer refuses the next block, even when both
//!   sides claim the same settings.
//!
//! Each hash takes its struct apart field by field with no `..`, so a new setting or a new piece of state
//! does not compile until someone decides whether it belongs here.
//!
//! WHAT THIS DOES NOT DO. It shows a difference; it does not stop anyone from running other rules. It says
//! nothing about a block maker who leaves someone out, or about worthless work that scores. If everyone
//! installs the same changed software, every hash still agrees: the change shows only against a block made
//! before it.

use std::collections::{HashMap, HashSet};

use noesis_core::pow::{hash, put};

use crate::consensus::{Mix, Validator};
use crate::jul::JulParams;
use crate::runtime::{commit_cell_identity, finality, finality_weight, Constitution, Ledger};
use crate::Cell;

/// The settings a chain runs under, as one hash.
///
/// The similarity floor, the money rate, the finality bars and the rest are covered by value. So are the
/// two finality numbers that are code constants, not settings (`FINALITY_MIX`, `MIN_DIM_BPS`): nothing in
/// a block or in the state shows them. Code that has no number (how novelty is computed) cannot be covered
/// here; [`state_hash`] catches that by its results.
pub fn rules_hash(c: &Constitution) -> [u8; 32] {
    let Constitution {
        mix,
        threshold_bps,
        quorum_floor_bps,
        horizon,
        decay_pos,
        theta_sim_q16,
        vesting_w,
        // Left out on purpose: how many waiting proposals one machine holds in memory. It decides no block's
        // validity and no score, so a small machine may set it lower and still be on the same chain.
        max_mempool: _,
        jul: JulParams { reward_num, reward_den },
        pow_enforced,
        pow_bits,
        submission_deposit,
        coinbase_split,
        work_clock_ceiling,
        clock_enforced,
        leak_grace,
        leak_horizon,
        genesis_unscored,
        control_binding,
        chain_id,
        key_rotation,
        key_change_delay_blocks,
        fingerprints,
        validators_hash,
    } = c;
    let mut b: Vec<u8> = b"noesis-rules-v1".to_vec();
    put_mix(&mut b, mix);
    for n in [threshold_bps, quorum_floor_bps, horizon, theta_sim_q16, vesting_w, reward_num, reward_den] {
        b.extend_from_slice(&n.to_le_bytes());
    }
    b.extend_from_slice(&pow_bits.to_le_bytes());
    b.extend_from_slice(&submission_deposit.to_le_bytes());
    b.extend_from_slice(&(coinbase_split.len() as u64).to_le_bytes());
    for (lock, bps) in coinbase_split {
        b.extend_from_slice(&lock.code_hash);
        put(&mut b, &lock.args);
        b.extend_from_slice(&bps.to_le_bytes());
    }
    for n in [work_clock_ceiling, leak_grace, leak_horizon, chain_id, key_change_delay_blocks] {
        b.extend_from_slice(&n.to_le_bytes());
    }
    for on in [decay_pos, pow_enforced, clock_enforced, genesis_unscored, control_binding, key_rotation, fingerprints] {
        b.push(*on as u8);
    }
    b.extend_from_slice(validators_hash);
    put_mix(&mut b, &finality::FINALITY_MIX);
    b.extend_from_slice(&finality::MIN_DIM_BPS.to_le_bytes());
    hash(&b)
}

/// The bonded validators a chain starts with, and the contributor key each one's standing is read from
/// ([`Constitution::validators_hash`]). They decide what is final and appear in no block.
pub fn validators_hash(set: &[(Vec<u8>, Validator)]) -> [u8; 32] {
    let mut b: Vec<u8> = b"noesis-validators-v1".to_vec();
    b.extend_from_slice(&(set.len() as u64).to_le_bytes());
    for (key, Validator { id, pow, pos, pom, last_heartbeat, staked_balance }) in set {
        put(&mut b, key);
        for n in [*id, *last_heartbeat, pow.to_bits(), pos.to_bits(), pom.to_bits(), staked_balance.to_bits()] {
            b.extend_from_slice(&n.to_le_bytes());
        }
    }
    hash(&b)
}

/// The results a chain has reached, as one hash: the same for every honest node that applied the same
/// blocks under the same rules.
///
/// Maps and sets are sorted first, because their iteration order differs from run to run. Finality weight
/// is included as computed, not left to be derived: it is what decides a vote.
pub fn state_hash(ledger: &Ledger, c: &Constitution) -> [u8; 32] {
    let Ledger {
        cells,
        index,
        pom,
        height,
        work,
        token_cells,
        spent_token_cells,
        finalized_at,
        // Left out on purpose: disputes are not in blocks yet, so two honest nodes can hold different ones,
        // and a hash over them would split the chain. Finality weight below is taken before disputes for the
        // same reason. When disputes enter blocks this belongs here.
        refuted: _,
        jul_supply,
        last_timestamp,
    } = ledger;
    let mut b: Vec<u8> = b"noesis-state-v1".to_vec();
    for n in [height, work, last_timestamp] {
        b.extend_from_slice(&n.to_le_bytes());
    }
    b.extend_from_slice(&jul_supply.issued().to_le_bytes());
    b.extend_from_slice(&index.root());
    b.extend_from_slice(&(cells.len() as u64).to_le_bytes());
    for cell in cells {
        b.extend_from_slice(&cell_hash(cell));
        // every finalized cell has a stamp; a missing one must not read as height 0
        match finalized_at.get(&cell.id) {
            None => b.push(0),
            Some(at) => {
                b.push(1);
                b.extend_from_slice(&at.to_le_bytes());
            }
        }
    }
    put_scores(&mut b, pom);
    put_scores(&mut b, &finality_weight(ledger, c, &HashSet::new()));
    put_sorted(&mut b, token_cells.iter().map(cell_hash).collect());
    put_sorted(&mut b, spent_token_cells.iter().copied().collect());
    hash(&b)
}

fn cell_hash(cell: &Cell) -> [u8; 32] {
    let mut b: Vec<u8> = b"noesis-cell-v1".to_vec();
    commit_cell_identity(&mut b, cell);
    hash(&b)
}

/// Exact bits: these are fixed settings, never the result of arithmetic, so they are the same on every CPU.
fn put_mix(b: &mut Vec<u8>, Mix { pow, pos, pom }: &Mix) {
    for x in [pow, pos, pom] {
        b.extend_from_slice(&x.to_bits().to_le_bytes());
    }
}

fn put_scores(b: &mut Vec<u8>, scores: &HashMap<Vec<u8>, u64>) {
    let mut sorted: Vec<_> = scores.iter().collect();
    sorted.sort();
    b.extend_from_slice(&(sorted.len() as u64).to_le_bytes());
    for (who, score) in sorted {
        put(b, who);
        b.extend_from_slice(&score.to_le_bytes());
    }
}

fn put_sorted(b: &mut Vec<u8>, mut hashes: Vec<[u8; 32]>) {
    hashes.sort();
    b.extend_from_slice(&(hashes.len() as u64).to_le_bytes());
    for h in &hashes {
        b.extend_from_slice(h);
    }
}
