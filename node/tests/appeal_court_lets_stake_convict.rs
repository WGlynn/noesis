//! OPEN GAP, pinned 2027-01-02. Not live: disputes are not carried in blocks.
//!
//! The rule everything else protects is that money never buys a say in what counts as contribution
//! (`docs/TOKENOMICS.md`, "The load-bearing invariant"). The appeal court breaks it. Its mix
//! (`dispute::DISPUTE_APPEAL`) gives stake 0.675 and mining 0.225, and the bar is 0.6667. So three quarters of
//! the stake and the mining convict together, and nearly all the stake (98.8%) convicts on its own.
//! The court was built that way on purpose, to overturn a cartel of contributors that protects its own
//! junk. The guard added on 2026-06-15 stops it from being turned on a defendant whose own standing
//! defends them. A newcomer has no standing, so the guard does not see them.
//!
//! These tests describe today's behaviour. When the court is fixed they should fail and be rewritten.

use noesis::consensus::Validator;
use noesis::dispute::{appeal_refutes_guarded, verdict_refutes, verdict_refutes_at, Tribunal};

fn v(id: u64, pow: f64, pos: f64, pom: f64) -> Validator {
    Validator { id, pow, pos, pom, last_heartbeat: 0, staked_balance: pos }
}

const NEWCOMER: u64 = 99;

/// Each side adds up to 100, so the mix is exactly what the constants say.
/// One holder has all the stake. Ten contributors have all the standing. A miner has all the work.
fn world() -> Vec<Validator> {
    let mut all = vec![v(1, 0.0, 100.0, 0.0), v(2, 100.0, 0.0, 0.0), v(NEWCOMER, 0.0, 0.0, 0.0)];
    all.extend((10..20).map(|id| v(id, 0.0, 0.0, 10.0)));
    all
}

#[test]
fn stake_alone_convicts_a_newcomer_every_contributor_defends() {
    let all = world();
    let stake_only = vec![all[0].clone()];

    // Nobody but the stakeholder votes to convict. The two earlier courts refuse.
    assert!(!verdict_refutes(&stake_only, &all, 0, 1000, 0));
    assert!(!verdict_refutes_at(Tribunal::FullMix, &stake_only, &all, 0, 1000, 0));

    // The appeal court convicts, and the guard lets it through.
    assert!(appeal_refutes_guarded(&stake_only, &all, NEWCOMER, 0, 1000, 0));
}

#[test]
fn three_quarters_of_stake_and_mining_convict_against_every_contributor_and_the_rest_of_the_money() {
    let mut all = vec![v(1, 75.0, 75.0, 0.0), v(2, 25.0, 25.0, 0.0), v(NEWCOMER, 0.0, 0.0, 0.0)];
    all.extend((10..20).map(|id| v(id, 0.0, 0.0, 10.0)));
    let accusers = vec![all[0].clone()];
    assert!(!verdict_refutes(&accusers, &all, 0, 1000, 0));
    assert!(!verdict_refutes_at(Tribunal::FullMix, &accusers, &all, 0, 1000, 0));
    assert!(appeal_refutes_guarded(&accusers, &all, NEWCOMER, 0, 1000, 0));
}

#[test]
fn the_guard_does_protect_a_defendant_whose_own_standing_defends_them() {
    // The same vote against someone who holds all the standing, with stake and work together.
    let all = vec![v(1, 100.0, 100.0, 0.0), v(2, 0.0, 0.0, 100.0)];
    let accusers = vec![all[0].clone()];
    assert!(verdict_refutes_at(Tribunal::AppealCourt, &accusers, &all, 0, 1000, 0));
    assert!(!appeal_refutes_guarded(&accusers, &all, 2, 0, 1000, 0));
}

#[test]
fn every_contributor_together_cannot_convict_without_money_or_mining_after_the_first_round() {
    let all = world();
    let contributors: Vec<Validator> = all.iter().filter(|x| x.pom > 0.0).cloned().collect();
    assert!(verdict_refutes(&contributors, &all, 0, 1000, 0));
    assert!(!verdict_refutes_at(Tribunal::FullMix, &contributors, &all, 0, 1000, 0));
    assert!(!verdict_refutes_at(Tribunal::AppealCourt, &contributors, &all, 0, 1000, 0));
}

/// The finality vote was moved to shares of each side on 2026-10-21 because raw units decided the mix.
/// The courts still add raw units. With the devnet's stake (three validators at 1000) against a young
/// record, stake alone convicts one court earlier.
#[test]
fn the_courts_still_add_raw_units_so_stake_can_win_the_full_mix_too() {
    let all = vec![v(1, 0.0, 3000.0, 0.0), v(2, 0.0, 0.0, 500.0), v(NEWCOMER, 0.0, 0.0, 0.0)];
    let stake_only = vec![all[0].clone()];
    assert!(verdict_refutes_at(Tribunal::FullMix, &stake_only, &all, 0, 1000, 0));
}
