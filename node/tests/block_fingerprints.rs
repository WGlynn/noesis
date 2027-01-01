//! A block says which rules it was made under and which results it builds on, so two nodes that differ on
//! either part ways at once instead of sharing a chain and holding different scores (2026-12-30).
//!
//! The hole, found while answering an outside reviewer: a node with the similarity floor set to 0 took the
//! same six blocks as everyone else and gave two of three authors nothing, with no error.

use noesis::chainspec::{mine, ChainSpec};
use noesis::commit_order::Committed;
use noesis::fingerprint::{finality_answers, genesis_hash, rules_hash, state_hash};
use noesis::identity_key::{self, key_cell, Pending, Record};
use noesis::runtime::{header_digest, validate_block, Block, Constitution, Node, Violation};
use noesis::wire::{decode_block, encode_block};
use noesis::{Cell, Script};

const POSTS: [(&[u8], &str); 6] = [
    (b"dave", "the quick brown fox jumps over the lazy dog near the river bank"),
    (b"erin", "a careful note on how the river floods the lower field each spring"),
    (b"frank", "measurements of rainfall for the lower field, taken near the river"),
    (b"dave", "a second note on the dog, the fox and the spring floods by the bank"),
    (b"erin", "rainfall and floods: how the lower field near the river changes each spring"),
    (b"frank", "an unrelated account of kiln glazes and winter light in the workshop"),
];

fn cell(id: u64, who: &[u8], text: &str) -> Cell {
    Cell {
        id,
        lock: Script { code_hash: [0; 32], args: who.to_vec() },
        type_script: Script { code_hash: [1; 32], args: who.to_vec() },
        parent: None,
        timestamp: id,
        data: text.as_bytes().to_vec(),
    }
}

/// `spec`'s chain with one block per post.
fn chain(spec: &ChainSpec) -> (Node, Vec<Block>) {
    let (mut n, _) = spec.genesis_node();
    let blocks = POSTS
        .iter()
        .enumerate()
        .map(|(i, (who, text))| {
            let h = i as u64 + 1;
            assert!(n.submit(cell(h, who, text), Committed { height: h, secret: [h as u8; 32] }));
            spec.produce_block(&mut n).expect("produced")
        })
        .collect();
    (n, blocks)
}

/// The testnet's rules at dev's easy target, so a test mines in milliseconds.
fn fast_testnet() -> ChainSpec {
    let mut t = ChainSpec::testnet();
    t.constitution.pow_bits = ChainSpec::dev().genesis_bits();
    t
}

fn reseal(mut b: Block, spec: &ChainSpec) -> Block {
    b.pow = None;
    mine(b, spec.genesis_bits())
}

type Change = (&'static str, fn(&mut Constitution));

/// Every setting, each moved to another value. `chain_id`, `max_mempool` and `submission_deposit` have their own
/// tests; `fingerprints` off means a block carries none, which has one too.
fn changes() -> Vec<Change> {
    vec![
        ("mix", |c| c.mix.pom = 0.7),
        ("threshold_bps", |c| c.threshold_bps += 1),
        ("quorum_floor_bps", |c| c.quorum_floor_bps += 1),
        ("horizon", |c| c.horizon += 1),
        ("decay_pos", |c| c.decay_pos = !c.decay_pos),
        ("theta_sim_q16", |c| c.theta_sim_q16 -= 1),
        ("vesting_w", |c| c.vesting_w += 1),
        ("jul.reward_num", |c| c.jul.reward_num += 1),
        ("jul.reward_den", |c| c.jul.reward_den += 1),
        ("pow_enforced", |c| c.pow_enforced = false),
        ("pow_bits", |c| c.pow_bits = 0x1f00_fffe),
        ("coinbase_split", |c| c.coinbase_split.push((Script { code_hash: [0; 32], args: b"x".to_vec() }, 1))),
        ("work_clock_ceiling", |c| c.work_clock_ceiling += 1),
        ("leak_grace", |c| c.leak_grace += 1),
        ("leak_horizon", |c| c.leak_horizon += 1),
        ("genesis_unscored", |c| c.genesis_unscored = !c.genesis_unscored),
        ("control_binding", |c| c.control_binding = !c.control_binding),
        ("key_change_delay_blocks", |c| c.key_change_delay_blocks += 1),
        ("clock_enforced", |c| c.clock_enforced = !c.clock_enforced),
        ("key_rotation", |c| c.key_rotation = !c.key_rotation),
    ]
}

// ---- the hole, closed ----

#[test]
fn a_node_that_changes_one_setting_refuses_the_first_block() {
    for spec in [ChainSpec::dev(), fast_testnet()] {
        let (_, blocks) = chain(&spec);
        for (name, change) in changes() {
            let mut other = spec.clone();
            change(&mut other.constitution);
            let (mut n, _) = other.genesis_node();
            let before = n.ledger.state_digest();
            let err = other.accept_block(&mut n, &blocks[0]).expect_err(name);
            assert!(err.contains("made under other rules"), "{name}: {err}");
            assert_eq!(n.ledger.state_digest(), before, "{name}: a refusal changes nothing");
        }
    }
}

/// `Node::new` refuses a deposit on both specs, so no node can run it; the hash still has to move, or it would
/// say two different rulebooks are the same.
#[test]
fn a_setting_a_node_cannot_boot_with_still_moves_the_hash() {
    let base = ChainSpec::dev().constitution;
    let changed = Constitution { submission_deposit: 1, ..base.clone() };
    assert_ne!(rules_hash(&changed), rules_hash(&base));
}

/// The finality decision is in no block and no result, so its answers on a fixed example are in the rules hash.
/// By hand, with `a` the voters' share of stake (500, 300, 150, 50) and `b` of standing (7, 90, 2, 1): final needs
/// a >= 1/2, b >= 1/2 and a + 2b >= 2. Without validator 2, b is at most 0.1. With it, a is short unless
/// validator 1 joins, or both 3 and 4 do (exactly half).
#[test]
fn the_rules_hash_holds_the_finality_answers_worked_out_by_hand() {
    let final_sets = [0b0011, 0b0111, 0b1011, 0b1111, 0b1110];
    let by_hand = final_sets.iter().fold(0u16, |bits, m| bits | 1 << m);
    for spec in [ChainSpec::dev(), ChainSpec::testnet()] {
        assert_eq!(finality_answers(&spec.constitution), by_hand);
    }
}

#[test]
fn another_start_is_another_rulebook() {
    let spec = ChainSpec::dev();
    let (_, blocks) = chain(&spec);
    let edits: [fn(&mut ChainSpec); 6] = [
        |s| s.genesis_token_cells.clear(),
        |s| s.genesis_token_cells[0].lock.args[0] ^= 1,
        |s| s.validators[0].1.pos = 9_000.0,
        |s| s.validators[0].0 = b"mallory".to_vec(),
        |s| s.validators.swap(0, 1),
        |s| drop(s.validators.pop()),
    ];
    for edit in edits {
        let mut other = spec.clone();
        edit(&mut other);
        let start = |s: &ChainSpec| genesis_hash(&s.validators, &s.genesis_token_cells);
        assert_ne!(start(&other), start(&spec));
        let (mut n, _) = other.genesis_node();
        assert!(other.accept_block(&mut n, &blocks[0]).unwrap_err().contains("made under other rules"));
    }
}

#[test]
fn a_smaller_waiting_room_is_the_same_rulebook() {
    let spec = ChainSpec::dev();
    let (producer, blocks) = chain(&spec);
    let mut small = spec.clone();
    small.constitution.max_mempool = 1;
    let (mut n, _) = small.genesis_node();
    for b in &blocks {
        small.accept_block(&mut n, b).unwrap();
    }
    assert_eq!(n.ledger.state_digest(), producer.ledger.state_digest());
}

#[test]
fn another_chain_is_still_refused_for_being_another_chain() {
    let (_, blocks) = chain(&ChainSpec::dev());
    let t = fast_testnet();
    let (n, _) = t.genesis_node();
    assert!(matches!(validate_block(&n.ledger, &blocks[0], &n.constitution), Err(Violation::WrongChain { .. })));
}

/// Software that claims the shared rules and computes something else. Its copy of the scores is off by one,
/// as if its scoring code had been edited, and it stamps the honest rules hash on what it makes.
#[test]
fn the_same_rules_with_another_answer_are_refused_one_block_later() {
    let spec = ChainSpec::dev();
    let (mut honest, _) = spec.genesis_node();
    let (mut other, _) = spec.genesis_node();
    let (_, blocks) = chain(&spec);
    spec.accept_block(&mut honest, &blocks[0]).unwrap();
    spec.accept_block(&mut other, &blocks[0]).unwrap();
    *other.ledger.pom.get_mut(b"dave".as_slice()).unwrap() -= 1;

    // following: it refuses the honest chain's next block
    let err = spec.accept_block(&mut other, &blocks[1]).unwrap_err();
    assert!(err.contains("builds on other results"), "{err}");

    // producing: honest nodes refuse its next block
    other.submit(cell(2, POSTS[1].0, POSTS[1].1), Committed { height: 2, secret: [2; 32] });
    let theirs = spec.produce_block(&mut other).expect("it can still make blocks for itself");
    assert_eq!(theirs.rules_hash, blocks[1].rules_hash, "it claims the same rules");
    let err = spec.accept_block(&mut honest, &theirs).unwrap_err();
    assert!(err.contains("builds on other results"), "{err}");
    spec.accept_block(&mut honest, &blocks[1]).expect("the honest chain goes on");
}

/// Everything a ledger holds, except the disputes that are not in blocks yet, moves the results hash.
#[test]
fn every_part_of_the_results_is_covered() {
    let spec = fast_testnet();
    let (n, _) = chain(&spec);
    let c = &n.constitution;
    let base = state_hash(&n.ledger, c);
    let edits: Vec<(&str, fn(&mut noesis::runtime::Ledger))> = vec![
        ("height", |l| l.height += 1),
        ("work clock", |l| l.work += 1),
        ("last timestamp", |l| l.last_timestamp += 1),
        ("JUL supply", |l| _ = l.jul_supply.credit(1)),
        ("a score", |l| *l.pom.values_mut().next().unwrap() += 1),
        ("a name with no score", |l| _ = l.pom.insert(b"ghost".to_vec(), 0)),
        ("a contribution's text", |l| l.cells[0].data.push(b'!')),
        ("the order of contributions", |l| l.cells.swap(2, 3)),
        ("when a contribution became final", |l| *l.finalized_at.get_mut(&3).unwrap() += 1),
        ("a missing final stamp", |l| _ = l.finalized_at.remove(&3)),
        ("a coin's amount", |l| l.token_cells.last_mut().unwrap().data[0] ^= 1),
        ("a coin's owner", |l| l.token_cells.last_mut().unwrap().lock.args.push(0)),
        ("a coin gone", |l| drop(l.token_cells.pop())),
        ("a spent coin", |l| _ = l.spent_token_cells.insert([7; 32])),
        ("the novelty index", |l| l.index.insert(12345)),
    ];
    for (what, edit) in edits {
        let mut l = n.ledger.clone();
        edit(&mut l);
        assert_ne!(state_hash(&l, c), base, "{what}");
    }
    // the order coins sit in memory is not a result
    let mut l = n.ledger.clone();
    l.token_cells.reverse();
    assert_eq!(state_hash(&l, c), base);
    // a dispute one node heard and another did not must not split them
    let mut l = n.ledger.clone();
    l.refuted.insert(3);
    assert_eq!(state_hash(&l, c), base);
}

// ---- no false alarm between honest nodes ----

#[test]
fn honest_nodes_agree_block_by_block() {
    for spec in [ChainSpec::dev(), fast_testnet()] {
        let (producer, blocks) = chain(&spec);
        // two replicas, so two independently seeded sets of hash maps
        let (mut a, _) = spec.genesis_node();
        let (mut b, _) = spec.genesis_node();
        for bl in &blocks {
            let bl = decode_block(&encode_block(bl)).unwrap();
            assert_eq!(bl.prev_state_hash, Some(state_hash(&a.ledger, &a.constitution)));
            spec.accept_block(&mut a, &bl).unwrap();
            spec.accept_block(&mut b, &bl).unwrap();
            assert_eq!(state_hash(&a.ledger, &a.constitution), state_hash(&b.ledger, &b.constitution));
        }
        assert_eq!(state_hash(&a.ledger, &a.constitution), state_hash(&producer.ledger, &producer.constitution));
    }
}

// ---- forging and leaving out ----

#[test]
fn a_block_without_fingerprints_is_refused_where_they_are_required_and_the_other_way_round() {
    let spec = ChainSpec::dev();
    let (n, _) = spec.genesis_node();
    let (_, blocks) = chain(&spec);
    let mut b = blocks[0].clone();
    b.rules_hash = None;
    assert!(matches!(
        validate_block(&n.ledger, &reseal(b, &spec), &n.constitution),
        Err(Violation::RulesDiffer { got: None, .. })
    ));
    let mut b = blocks[0].clone();
    b.prev_state_hash = None;
    assert!(matches!(
        validate_block(&n.ledger, &reseal(b, &spec), &n.constitution),
        Err(Violation::ResultsDiffer { got: None, .. })
    ));

    // a chain that does not use them refuses a block that claims one, so a claim nobody checks never lands
    let plain = Node::new(0, vec![], Constitution::default());
    let mut b = plain_block();
    assert!(plain.validate(&b));
    b.rules_hash = Some([7; 32]);
    assert!(!plain.validate(&b));
    b.rules_hash = None;
    b.prev_state_hash = Some([7; 32]);
    assert!(!plain.validate(&b));
}

/// A digit changed after mining is damage, and is named as damage, not as somebody on other rules. At the real
/// testnet target, so a changed block never meets it by luck.
#[test]
fn a_damaged_fingerprint_is_not_called_other_rules() {
    let spec = ChainSpec::testnet();
    let (mut n, _) = spec.genesis_node();
    let (fresh, _) = spec.genesis_node();
    n.submit(cell(1, POSTS[0].0, POSTS[0].1), Committed { height: 1, secret: [1; 32] });
    let good = spec.produce_block(&mut n).expect("produced");
    assert_eq!(validate_block(&fresh.ledger, &good, &fresh.constitution), Ok(()));
    let mut rules = good.clone();
    rules.rules_hash.as_mut().unwrap()[5] ^= 1;
    let mut results = good.clone();
    results.prev_state_hash.as_mut().unwrap()[5] ^= 1;
    for b in [rules, results] {
        assert_eq!(validate_block(&fresh.ledger, &b, &fresh.constitution), Err(Violation::PowUnmet));
    }
    // the same block, whole, shown to a node on other rules is a difference of rules
    let mut other = spec.clone();
    other.constitution.theta_sim_q16 = 0;
    let (o, _) = other.genesis_node();
    assert!(matches!(validate_block(&o.ledger, &good, &o.constitution), Err(Violation::RulesDiffer { .. })));
}

/// The results check rescores the whole chain, so a block without work is refused before it.
#[test]
fn a_block_with_no_work_does_not_buy_a_rescoring() {
    let spec = ChainSpec::dev();
    let (n, _) = spec.genesis_node();
    let mut b = chain(&spec).1[0].clone();
    b.pow = None;
    b.prev_state_hash = Some([7; 32]);
    assert_eq!(validate_block(&n.ledger, &b, &n.constitution), Err(Violation::PowMissing));
}

#[test]
fn the_mined_seal_covers_both_fingerprints() {
    let (_, blocks) = chain(&ChainSpec::dev());
    let base = header_digest(&blocks[1]);
    let mut rules = blocks[1].clone();
    rules.rules_hash = Some([7; 32]);
    let mut results = blocks[1].clone();
    results.prev_state_hash = Some([7; 32]);
    let mut swapped = blocks[1].clone();
    std::mem::swap(&mut swapped.rules_hash, &mut swapped.prev_state_hash);
    let mut one = blocks[1].clone();
    one.rules_hash = None;
    let mut other = blocks[1].clone();
    other.prev_state_hash = None;
    let all = [base, header_digest(&rules), header_digest(&results), header_digest(&swapped), header_digest(&one), header_digest(&other)];
    let distinct: std::collections::HashSet<_> = all.iter().collect();
    assert_eq!(distinct.len(), all.len());
}

// ---- what must not move ----

fn plain_block() -> Block {
    Block::assemble(1, &[(cell(1, b"dave", "a plain block"), Committed { height: 1, secret: [9; 32] })])
}

fn hex(h: [u8; 32]) -> String {
    h.iter().map(|b| format!("{b:02x}")).collect()
}

/// Measured on c8737c54, before blocks carried fingerprints: a block without them keeps its hash.
#[test]
fn a_block_without_fingerprints_keeps_the_hash_it_had_before() {
    assert_eq!(hex(header_digest(&plain_block())), "da88cac2364c56bc440dc67927c6d09051951d4b605b78ca5f649aee82165670");
    let json = String::from_utf8(encode_block(&plain_block())).unwrap();
    let old = json.replace(",\"rules_hash\":null,\"prev_state_hash\":null", "");
    assert!(!old.contains("rules_hash"));
    let back = decode_block(old.as_bytes()).unwrap();
    assert_eq!((back.rules_hash, back.prev_state_hash), (None, None));
}

/// One fixed history and its results, written down. It holds two identities whose key change comes due in the
/// next block, one of them frozen, so a program that answers "which key speaks for them now" differently gets
/// another hash even before anyone uses the key. If this fails, scoring, finality weight, the key rule or the
/// hash itself changed, and every node on the old program will refuse the new one's blocks.
#[test]
fn the_results_of_a_fixed_history_have_not_changed() {
    let (mut n, _) = chain(&ChainSpec::dev());
    let base = hex(state_hash(&n.ledger, &n.constitution));
    for (who, frozen) in [([1u8; 32], false), ([2; 32], true)] {
        let pending = Some(Pending { change: identity_key::Change::Rotation, new_root: [9; 32], effective_at: 7 });
        let stored = Record { frozen, pending, ..Record::birth([3; 32], [4; 32]) };
        assert_eq!((stored.at(6).generation, stored.at(7).generation), (0, if frozen { 0 } else { 1 }));
        n.ledger.token_cells.push(key_cell(&who, &stored));
    }
    assert_eq!(n.ledger.height, 6);
    assert_eq!((base.as_str(), hex(state_hash(&n.ledger, &n.constitution)).as_str()), ("b7b5bfb82ff66d0fe85c8a673c8dd31788c1e6659b0646fe4e0869d744a35715", "26ef04c4b49c119bb657d063a3154f5e7f70e6d066b97bec5b3eeec6f49dc0c7"));
}

/// The rules each public chain spec runs, written down. If this fails, a rule changed: that may be right, but
/// it needs a line in the diff that says so, and every node on the old rules will refuse the new ones.
#[test]
fn the_published_rules_have_not_changed() {
    let of = |s: ChainSpec| hex(rules_hash(&s.genesis_node().0.constitution));
    assert_eq!(of(ChainSpec::dev()), "20d9872c5d129366b3f261f407c0726c36a6dfe25de8e5a1835332f36097788c");
    assert_eq!(of(ChainSpec::testnet()), "8aed81a60d17cce03d50c659e087103ed53bca8ee24c2ce89ac58d4206eebe73");
}
