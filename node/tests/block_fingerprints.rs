//! A block says which rules it was made under and which results it builds on, so two nodes that differ on
//! either part ways at once instead of sharing a chain and holding different scores (2026-12-30).
//!
//! The hole, found while answering an outside reviewer: a node with the similarity floor set to 0 took the
//! same six blocks as everyone else and gave two of three authors nothing, with no error.

use noesis::chainspec::{mine, ChainSpec};
use noesis::commit_order::Committed;
use noesis::fingerprint::{rules_hash, state_hash, validators_hash};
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

/// Every setting, each moved to another value. `chain_id` and `max_mempool` have their own tests.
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

/// These two are refused at genesis by `Node::new` on both specs, so no node can run them; the hash still
/// has to move, or it would say two different rulebooks are the same.
#[test]
fn settings_a_node_cannot_boot_with_still_move_the_hash() {
    let base = Constitution::default();
    for change in [(|c| c.submission_deposit = 1) as fn(&mut Constitution), |c| c.pow_enforced = true] {
        let mut c = base.clone();
        change(&mut c);
        assert_ne!(rules_hash(&c), rules_hash(&base));
    }
}

#[test]
fn another_validator_set_is_another_rulebook() {
    let spec = ChainSpec::dev();
    let (_, blocks) = chain(&spec);
    let edits: [fn(&mut ChainSpec); 4] = [
        |s| s.validators[0].1.pos = 9_000.0,
        |s| s.validators[0].0 = b"mallory".to_vec(),
        |s| s.validators.swap(0, 1),
        |s| drop(s.validators.pop()),
    ];
    for edit in edits {
        let mut other = spec.clone();
        edit(&mut other);
        assert_ne!(validators_hash(&other.validators), validators_hash(&spec.validators));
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

/// The rules each public chain spec runs, written down. If this fails, a rule changed: that may be right, but
/// it needs a line in the diff that says so, and every node on the old rules will refuse the new ones.
#[test]
fn the_published_rules_have_not_changed() {
    let of = |s: ChainSpec| hex(rules_hash(&s.genesis_node().0.constitution));
    assert_eq!(of(ChainSpec::dev()), "cf21994ae766aaac0c2b0fa4c56063b78e550c9793eabd15ccb2422131b1b629");
    assert_eq!(of(ChainSpec::testnet()), "ba7149ad03fb0824a13a0a8eac29edefa52c0a3c39d2308e205c36084c90ae0d");
}
