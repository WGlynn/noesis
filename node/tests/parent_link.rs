//! Provenance integrity in the rulebook (2026-12-20): rules (14) `DuplicateCellId` and (15)
//! `ParentNotCommitted` in `validate_block`. Before them, only the RPC door refused a dangling parent,
//! so a producer could commit a dangling, self, same-block or forward parent, or reuse an id to
//! re-point one; a two-cell parent cycle then earned `value_v5` downstream flow with no outside use
//! (measured: about 167 and 146 for the pair, 0 for the same cells as roots). Found while reviewing an
//! outside contributor's adversarial sim. Each test names the anti-theater break that turns it RED.

use noesis::commit_order::Committed;
use noesis::runtime::{apply_block, validate_block, Block, Constitution, Ledger, Violation};
use noesis::{Cell, Script};

fn cell(id: u64, who: &[u8], parent: Option<u64>, tag: &str) -> Cell {
    Cell {
        id,
        lock: Script { code_hash: [0u8; 32], args: b"own".to_vec() },
        type_script: Script { code_hash: [1u8; 32], args: who.to_vec() },
        parent,
        timestamp: 0,
        data: body(tag),
    }
}
// distinct bodies (a tag-seeded word stream), so the similarity floor does not zero them before
// provenance matters
fn body(tag: &str) -> Vec<u8> {
    let mut s: u64 = tag.bytes().fold(0xcbf29ce484222325, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3));
    let words = ["vertex", "ledger", "quorum", "lemma", "kernel", "sieve", "orbit", "tensor", "glyph", "prism", "delta", "fable"];
    let mut out = String::new();
    for _ in 0..40 {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        out.push_str(words[(s % 12) as usize]);
        out.push_str(&format!("{} ", s % 97));
    }
    out.into_bytes()
}
fn block(h: u64, cells: Vec<Cell>) -> Block {
    let props: Vec<(Cell, Committed)> = cells
        .into_iter()
        .enumerate()
        .map(|(i, x)| (x, Committed { height: h, secret: [(h as u8) * 16 + i as u8; 32] }))
        .collect();
    Block::assemble(h, &props)
}
// a ledger holding one root (id 1, alice) and one honest child (id 2, bob builds on 1)
fn seeded() -> Ledger {
    let c = Constitution::default();
    let l = apply_block(Ledger::new(), &block(1, vec![cell(1, b"alice", None, "root")]), &c).expect("root");
    apply_block(l, &block(2, vec![cell(2, b"bob", Some(1), "builds")]), &c).expect("honest child")
}
fn check(l: &Ledger, cells: Vec<Cell>) -> Result<(), Violation> {
    validate_block(l, &block(l.height + 1, cells), &Constitution::default())
}

/// An honest link (parent committed in an earlier block) and a root both validate, and the honest
/// ancestor earns downstream flow. ANTI-THEATER: tighten rule (15) to refuse every parent, or count the
/// block's own cells as taken in rule (14) twice ⇒ RED.
#[test]
fn honest_links_and_roots_still_validate() {
    let l = seeded();
    assert_eq!(check(&l, vec![cell(3, b"carol", Some(2), "next"), cell(4, b"dave", None, "fresh root")]), Ok(()));
    let v = noesis::value::value_v5(&l.cells, 0.8, 0.85, 200, 8.0);
    assert!(v[0] > 0.0, "alice earns because bob built on her: {v:?}");
}

/// Every malformed parent is refused with its reason. ANTI-THEATER: delete rule (15) ⇒ all four go
/// RED (they validated before 2026-12-20); check `parent` against the block's own cells too ⇒ the
/// same-block and two-cell-cycle cases go RED.
#[test]
fn malformed_parents_are_refused() {
    let l = seeded();
    let pnc = |cell, parent| Err(Violation::ParentNotCommitted { cell, parent });
    assert_eq!(check(&l, vec![cell(3, b"carol", Some(999), "dangling")]), pnc(3, 999), "dangling");
    assert_eq!(check(&l, vec![cell(3, b"carol", Some(3), "self")]), pnc(3, 3), "self-parent");
    assert_eq!(
        check(&l, vec![cell(3, b"carol", None, "a"), cell(4, b"dave", Some(3), "b")]),
        pnc(4, 3),
        "same-block parent (not yet finalized, as at the RPC door)"
    );
    assert_eq!(
        check(&l, vec![cell(3, b"dave", Some(4), "cyc-a"), cell(4, b"erin", Some(3), "cyc-b")]),
        pnc(3, 4),
        "two-cell cycle / forward parent"
    );
}

/// An id names one cell. ANTI-THEATER: delete rule (14) ⇒ RED, and the re-point below then rebuilds a
/// cycle past rule (15): cell 4 (no parent), cell 5 (parent 4), then a second cell 4 with parent 5.
#[test]
fn reused_ids_are_refused() {
    let l = seeded();
    assert_eq!(check(&l, vec![cell(2, b"mallory", None, "reuse")]), Err(Violation::DuplicateCellId { cell: 2 }), "id taken by a committed cell");
    assert_eq!(
        check(&l, vec![cell(3, b"carol", None, "x"), cell(3, b"dave", None, "y")]),
        Err(Violation::DuplicateCellId { cell: 3 }),
        "id repeated within the block"
    );
    let c = Constitution::default();
    let l = apply_block(l, &block(3, vec![cell(4, b"dave", None, "cyc-a")]), &c).expect("a");
    let l = apply_block(l, &block(4, vec![cell(5, b"erin", Some(4), "cyc-b")]), &c).expect("b");
    assert_eq!(check(&l, vec![cell(4, b"dave", Some(5), "re-point")]), Err(Violation::DuplicateCellId { cell: 4 }), "re-pointing an id to close a cycle");
}

/// `apply_block` refuses through the same gate, so no path commits the cycle. ANTI-THEATER: make
/// `apply_block` skip `validate_block` ⇒ RED.
#[test]
fn apply_block_refuses_the_cycle() {
    let r = apply_block(
        seeded(),
        &block(3, vec![cell(3, b"dave", Some(4), "cyc-a"), cell(4, b"erin", Some(3), "cyc-b")]),
        &Constitution::default(),
    );
    assert_eq!(r.err(), Some(Violation::ParentNotCommitted { cell: 3, parent: 4 }));
}
