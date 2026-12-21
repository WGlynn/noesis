//! Fresh token cells (2026-12-21): a tx output may not recreate a token cell that is live, was ever
//! retired, or is also produced in the same block. Before this rule (a) a signed payment replayed once its
//! input was paid back in the same shape, control binding on, and (b) two identical outputs both retired on
//! one spend and destroyed value. ANTI-THEATER: delete the FRESH OUTPUTS check in
//! `runtime::conserve_and_single_use` ⇒ every test here but `a_payment_back_with_a_new_id_lands` goes RED.

use noesis::commit_order::Committed;
use noesis::runtime::*;
use noesis::subblock::{validate_sub_block, SubBlock, SubBlockViolation};
use noesis::{jul, tokens::fungible, Cell, Script};
use noesis_core::{lamport, tx};

const SA: [u8; 32] = [1; 32];
const SB: [u8; 32] = [2; 32];

fn rules() -> Constitution {
    Constitution { control_binding: true, ..Default::default() }
}
fn root(seed: &[u8; 32]) -> [u8; 32] {
    lamport::keygen_root(seed)
}
fn contribution(id: u64, data: Vec<u8>) -> Cell {
    Cell {
        id,
        lock: Script { code_hash: [0; 32], args: b"own".to_vec() },
        type_script: Script { code_hash: [1; 32], args: b"author".to_vec() },
        parent: None,
        timestamp: 0,
        data,
    }
}
fn block(h: u64, txs: Vec<TokenTx>) -> Block {
    let cell = contribution(1000 + h, format!("contribution number {h} in this test chain").into_bytes());
    Block::assemble(h, &[(cell, Committed { height: h, secret: [h as u8; 32] })]).with_token_txs(txs)
}
fn cell(id: u64, seed: &[u8; 32], amount: u128) -> Cell {
    Cell {
        id,
        lock: Script { code_hash: [0; 32], args: root(seed).to_vec() },
        type_script: Script { code_hash: jul::JUL_CODE_HASH, args: jul::JUL_ISSUER.to_vec() },
        parent: None,
        timestamp: 0,
        data: fungible::encode(amount),
    }
}
/// A JUL tx spending one input, signed by its owner.
fn pay(seed: &[u8; 32], input: Cell, outputs: Vec<Cell>) -> TokenTx {
    fn view(c: &Cell) -> tx::CellView<'_> {
        tx::CellView {
            id: c.id,
            lock_code_hash: &c.lock.code_hash,
            lock_args: &c.lock.args,
            type_code_hash: &c.type_script.code_hash,
            type_args: &c.type_script.args,
            data: &c.data,
        }
    }
    let outs: Vec<_> = outputs.iter().map(view).collect();
    let digest = tx::tx_digest(TokenStandard::Fungible as u8, &jul::JUL_CODE_HASH, jul::JUL_ISSUER, &[view(&input)], &outs);
    TokenTx {
        standard: TokenStandard::Fungible,
        code_hash: jul::JUL_CODE_HASH,
        args: jul::JUL_ISSUER.to_vec(),
        inputs: vec![input],
        outputs,
        auths: vec![lamport::sign(seed, &digest)],
    }
}
fn holding(c: Cell) -> Ledger {
    let mut l = Ledger::new();
    l.token_cells.push(c);
    l
}
const REFUSED: Option<Violation> = Some(Violation::TokenTxInvalidOrDoubleSpend);

/// The replay needs the spent cell back; paying it back is what is refused.
#[test]
fn a_spent_cell_cannot_be_recreated_so_its_signature_cannot_replay() {
    let l = holding(cell(1, &SA, 5));
    let l = apply_block(l, &block(1, vec![pay(&SA, cell(1, &SA, 5), vec![cell(2, &SB, 5)])]), &rules()).expect("alice pays bob");
    let back = pay(&SB, cell(2, &SB, 5), vec![cell(1, &SA, 5)]);
    assert_eq!(apply_block(l.clone(), &block(2, vec![back]), &rules()).err(), REFUSED);
    // `parent`/`timestamp` are outside the signed identity, so changing them must not get around the rule
    let mut disguised = cell(1, &SA, 5);
    (disguised.parent, disguised.timestamp) = (Some(9), 9);
    let back = pay(&SB, cell(2, &SB, 5), vec![disguised]);
    assert_eq!(apply_block(l, &block(2, vec![back]), &rules()).err(), REFUSED);
}

#[test]
fn a_payment_back_with_a_new_id_lands() {
    let first = pay(&SA, cell(1, &SA, 5), vec![cell(2, &SB, 5)]);
    let l = apply_block(holding(cell(1, &SA, 5)), &block(1, vec![first.clone()]), &rules()).expect("alice pays bob");
    let back = pay(&SB, cell(2, &SB, 5), vec![cell(3, &SA, 5)]);
    let l = apply_block(l, &block(2, vec![back]), &rules()).expect("bob pays alice with a fresh cell");
    assert_eq!(apply_block(l, &block(3, vec![first]), &rules()).err(), REFUSED, "the old payment stays spent");
}

#[test]
fn identical_cells_are_refused_in_one_tx_across_txs_and_against_live_cells() {
    let twice = pay(&SB, cell(1, &SB, 10), vec![cell(2, &SA, 5), cell(2, &SA, 5)]);
    assert_eq!(validate_block(&holding(cell(1, &SB, 10)), &block(1, vec![twice]), &rules()).err(), REFUSED, "one tx");

    let mut l = holding(cell(1, &SA, 5));
    l.token_cells.push(cell(4, &SB, 5));
    let t1 = pay(&SA, cell(1, &SA, 5), vec![cell(2, &SB, 5)]);
    let t2 = pay(&SB, cell(4, &SB, 5), vec![cell(2, &SB, 5)]);
    assert_eq!(validate_block(&l, &block(1, vec![t1.clone()]), &rules()), Ok(()), "each lands alone");
    assert_eq!(validate_block(&l, &block(1, vec![t2.clone()]), &rules()), Ok(()));
    assert_eq!(validate_block(&l, &block(1, vec![t1, t2]), &rules()).err(), REFUSED, "two txs in one block");

    let copy_live = pay(&SA, cell(1, &SA, 5), vec![cell(4, &SB, 5)]);
    assert_eq!(validate_block(&l, &block(1, vec![copy_live]), &rules()).err(), REFUSED, "a live cell");
}

/// The fast tier refuses the recreated cell too, across sub-blocks of one interval.
#[test]
fn a_sub_block_cannot_recreate_a_cell_an_earlier_one_spent() {
    let l = holding(cell(1, &SA, 5));
    let sub = |seq, t| SubBlock { ordering_height: 0, seq, producer: b"p".to_vec(), txs: vec![t] };
    let s0 = sub(0, pay(&SA, cell(1, &SA, 5), vec![cell(2, &SB, 5)]));
    assert_eq!(validate_sub_block(&l, &[], &s0, 0, true), Ok(()));
    let bad = sub(1, pay(&SB, cell(2, &SB, 5), vec![cell(1, &SA, 5)]));
    assert_eq!(validate_sub_block(&l, &[s0.clone()], &bad, 0, true), Err(SubBlockViolation::TxInvalidOrDoubleSpend));
    let good = sub(1, pay(&SB, cell(2, &SB, 5), vec![cell(3, &SA, 5)]));
    assert_eq!(validate_sub_block(&l, &[s0], &good, 0, true), Ok(()));
}

/// A forfeited bond is retired too. ANTI-THEATER: drop the `spent_token_cells` insert at the burn ⇒ RED.
#[test]
fn a_burned_bond_cell_cannot_be_recreated() {
    let c = Constitution { submission_deposit: 5, ..Default::default() };
    let mut l = holding(cell(1, &SA, 5));
    l.token_cells.push(cell(2, &SA, 5));
    l.token_cells.push(cell(4, &SB, 5));
    let bonded = |h: u64, deposit: u64, txs| {
        let same = contribution(h, b"the same sentence, submitted twice".to_vec());
        Block::assemble(h, &[(same, Committed { height: h, secret: [h as u8; 32] })])
            .with_bonds(vec![Bond { for_cell: h, deposit: cell(deposit, &SA, 5), auth: vec![] }])
            .with_token_txs(txs)
    };
    let l = apply_block(l, &bonded(1, 1, vec![]), &c).expect("novel: refunded");
    let l = apply_block(l, &bonded(2, 2, vec![]), &c).expect("a copy: forfeited");
    assert!(!l.token_cells.iter().any(|x| x.id == 2), "the bond burned");
    let recreate = pay(&SB, cell(4, &SB, 5), vec![cell(2, &SA, 5)]);
    assert_eq!(validate_block(&l, &bonded(3, 1, vec![recreate]), &c).err(), REFUSED);
}
