//! OPEN GAP, pinned 2027-01-02: the ring alarm and the ring penalty also hit honest people.
//!
//! `attribution_cycle_energy` is zero only when one ranking fits every link exactly. Work without any cycle can
//! miss that: B builds on A, and C builds on both. And `attribution_circulation` counts two people who take
//! turns building on each other. `dispute::collusion_slash` charges everyone in both cases.
//!
//! The in-crate tests that say honest people are spared use one-way trees, where that is true.
//!
//! SCOPE: nothing in the running node calls the detectors or the penalty. They are a reason to look, not a verdict.
//! When a rule tells these cases from a ring, invert the two open-gap tests.
//! ANTI-THEATER: the first test is the control. On a one-way tree the same calls stay silent.
use noesis::dispute::collusion_slash;
use noesis::{attribution_circulation, attribution_cycle_energy, Cell, Script};

const HARM: f64 = 2.0;

fn cell(id: u64, who: u8, parent: Option<u64>) -> Cell {
    Cell {
        id,
        lock: Script { code_hash: [1; 32], args: vec![who] },
        type_script: Script { code_hash: [0xB0; 32], args: vec![who] },
        parent,
        timestamp: id,
        data: format!("work number {id} by {who}").into_bytes(),
    }
}

fn charged(cells: &[Cell]) -> Vec<u8> {
    collusion_slash(cells, HARM).slashes.iter().filter(|(_, x)| *x > 1e-6).map(|(w, _)| w[0]).collect()
}

#[test]
fn a_one_way_tree_stays_silent_control() {
    let tree = [cell(0, 1, None), cell(1, 2, Some(0)), cell(2, 3, Some(0)), cell(3, 4, Some(1))];
    assert_eq!(attribution_circulation(&tree), 0);
    assert!(attribution_cycle_energy(&tree) < 1e-6);
    assert!(charged(&tree).is_empty());
}

#[test]
fn building_on_two_related_works_is_flagged_open_gap() {
    // Person 2 builds on person 1. Person 3 builds on both. No cycle anywhere.
    let honest = [cell(0, 1, None), cell(1, 2, Some(0)), cell(2, 3, Some(1)), cell(3, 3, Some(0))];
    assert_eq!(attribution_circulation(&honest), 0);
    assert!((attribution_cycle_energy(&honest) - 1.0 / 3.0).abs() < 1e-6);
    assert_eq!(charged(&honest), vec![1, 2, 3], "all three honest people are charged");
}

#[test]
fn taking_turns_is_flagged_open_gap() {
    // Person 2 builds on person 1's work, and later person 1 builds on person 2's.
    let honest = [cell(0, 1, None), cell(1, 2, Some(0)), cell(2, 1, Some(1))];
    assert_eq!(attribution_circulation(&honest), 1);
    assert_eq!(charged(&honest), vec![1, 2], "both honest people are charged");
}
