//! Pinned gap: who may file a dispute, and at what price, is written in the design but not checked in code.
//! `docs/DISPUTE-SLASHING.md` section 2 asks for a vested-standing holder and a bond of at least `B_min`.
//! `challenge_admissible` reads neither. Which filing rule is right is open
//! (`docs/research/changing-the-measure-2026-12-28.md`), so this pins today's behavior and does not pick one.
use noesis::dispute::{challenge_admissible, Challenge, Params, VestingEntry};

#[test]
fn anyone_can_file_with_no_standing_and_no_bond_today_open_gap() {
    let p = Params { window: 10, lambda: 1.0, alpha: 0.5, beta: 0.5, gamma: 0.1 };
    let entries = vec![VestingEntry { cell_id: 7, amount: 10.0, realized_epoch: 0 }];
    let c = Challenge { target: 7, challenger: b"no standing anywhere".to_vec(), bond: 0.0, opened_epoch: 5 };
    assert!(challenge_admissible(&entries, &c, &p), "a zero-bond filing from an unknown key is admitted today");

    // Control: the one rule that is checked. Once the value has vested, nobody can file.
    let late = Challenge { opened_epoch: 10, ..c };
    assert!(!challenge_admissible(&entries, &late, &p), "vested value can no longer be challenged");
}
