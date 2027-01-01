//! M2a-1 — PoW work-dimension arithmetic + data model (additive; no consensus wiring yet).
//!
//! Proves the portable target math (`noesis_core::pow`) and the additive block data model
//! (`PowSeal` + `Block.pow` + wire serde-default) are correct and replay-parity-safe BEFORE M2a-2
//! wires them into `validate_block`/`block_work`. The retarget rule + every numeric constant
//! (genesis bits, interval, Ergon params) are ⚑ M3 and deliberately absent. Each test names the
//! anti-theater break that turns it RED.

use noesis::runtime::{Block, PowSeal};
use noesis::wire::{decode_block, encode_block};
use noesis_core::pow::moore_decay_q32;
use noesis_core::pow::{
    compact_to_target, hash, next_target, put, target_to_compact, work_from_target, RetargetParams,
};

fn empty_block(pow: Option<PowSeal>) -> Block {
    // A wire test needs a Block value, not a consensus-valid one (encode/decode never validates).
    Block { chain_id: 0, height: 7, cells: vec![], coords: vec![], token_txs: vec![], coinbase: None, pow, timestamp: None, bonds: vec![], subblock_root: None, parent_hash: None, rules_hash: None, prev_state_hash: None }
}

// ---- core target math ----

/// A compact target must reject every malformed encoding rather than silently decode a bad target.
#[test]
fn compact_to_target_rejects_malformed() {
    assert!(compact_to_target((3 << 24) | 0x0080_0001).is_none(), "sign bit set must reject");
    assert!(compact_to_target(5 << 24).is_none(), "zero mantissa must reject");
    assert!(compact_to_target(0x0000_0001).is_none(), "exponent 0 ⇒ zero target must reject");
    assert!(compact_to_target((40 << 24) | 0x0000_0001).is_none(), "byte overflow must reject");
    // ANTI-THEATER: drop the sign-bit, final-all-zero-target, or byte-overflow guard ⇒ the matching
    // case returns Some ⇒ RED. (The zero-mantissa guard is a redundant early-out subsumed by the final
    // all-zero-target check, so it alone is not independently exercised here — Council 2026-07-13.)
}

/// A well-formed compact target decodes, and a HARDER (smaller) target is worth strictly MORE work.
/// This is the property `block_work` will rely on: work is monotone in mined difficulty.
#[test]
fn work_is_monotone_in_difficulty() {
    let hard = compact_to_target((3 << 24) | 0x0000_0002).expect("target = 2 decodes"); // tiny target
    let easy = compact_to_target((32 << 24) | 0x0000_ffff).expect("~2^248 target decodes"); // huge target
    assert!(
        work_from_target(&hard) > work_from_target(&easy),
        "a harder (smaller) target must yield more work: hard={} easy={}",
        work_from_target(&hard),
        work_from_target(&easy)
    );
    // a mid pair keeps the order too (no accidental inversion at scale)
    let mid_hard = compact_to_target((10 << 24) | 0x0000_ffff).unwrap();
    let mid_easy = compact_to_target((30 << 24) | 0x0000_ffff).unwrap();
    assert!(work_from_target(&mid_hard) >= work_from_target(&mid_easy));
    // ANTI-THEATER: invert the compare in the long division (ge branch) ⇒ work decreases with
    // difficulty ⇒ RED.
}

/// The easiest possible target (all-ones) is worth the MINIMUM work of 1, and a hard target
/// saturates to u64::MAX (bounded, never wraps).
#[test]
fn work_is_floored_at_one_and_saturates() {
    assert_eq!(work_from_target(&[0xff; 32]), 1, "easiest target ⇒ minimum work 1");
    // target = 2 (NOT 1): its true quotient's low 64 bits are 0x5555_5555_5555_5555, which DIFFERS
    // from u64::MAX — so a wrap (from a missing saturation guard) is distinguishable here, unlike
    // target = 1 whose low 64 bits happen to equal u64::MAX (Council 2026-07-13).
    let hard = compact_to_target((3 << 24) | 0x0000_0002).expect("target = 2 decodes");
    assert_eq!(work_from_target(&hard), u64::MAX, "target 2 ⇒ ~2^255 work ⇒ saturates, never wraps");
    // ANTI-THEATER: remove the `target + 1` overflow early-return (`return 1`) ⇒ all-ones divides by a
    // wrapped-to-0 divisor ⇒ yields u64::MAX not 1 ⇒ the first assert goes RED. Remove the
    // `q > u64::MAX >> 1` saturation guard ⇒ target=2 wraps to 0x5555_5555_5555_5555 ≠ u64::MAX ⇒ the
    // second assert goes RED.
}

/// `target_to_compact` is the strict inverse of `compact_to_target` on the canonical compact space:
/// every `bits` the decoder accepts survives a compact→target→compact round-trip. This is the exact
/// property the M3 retarget controller relies on to emit a candidate block's `bits` from a target.
#[test]
fn target_to_compact_roundtrips_canonical_bits() {
    // canonical nBits: sign bit clear, no redundant leading-zero mantissa byte — except the sign-forced
    // leading zero in 0x1d00ffff, the real Bitcoin max target.
    for &bits in &[0x0102_0000u32, 0x0512_3456, 0x1b04_04cb, 0x1d00_ffff] {
        let target = compact_to_target(bits).expect("canonical bits decode");
        assert_eq!(
            target_to_compact(&target),
            Some(bits),
            "compact→target→compact must round-trip: {bits:#010x}"
        );
    }
    // a wider sweep across exponents with a fixed canonical mantissa (0x0abcde, sign bit clear).
    for exp in 4u32..=32 {
        let bits = (exp << 24) | 0x000a_bcde;
        let target = compact_to_target(bits).expect("swept canonical bits decode");
        assert_eq!(target_to_compact(&target), Some(bits), "round-trip must hold at exponent {exp}");
    }
    // ANTI-THEATER: return a constant, or drop the `size` computation ⇒ the swept exponents no longer
    // match ⇒ RED.
}

/// The encoder never lets the mantissa's top bit read as a sign bit — it grows the exponent and inserts
/// a leading-zero mantissa byte instead (why Bitcoin's max target is 0x1d00ffff, not 0x1cffff00).
#[test]
fn target_to_compact_never_sets_the_sign_bit() {
    // the real Bitcoin max target must encode to its canonical 0x1d00ffff.
    let max_target = compact_to_target(0x1d00_ffff).unwrap();
    assert_eq!(target_to_compact(&max_target), Some(0x1d00_ffff), "max target ⇒ canonical 0x1d00ffff");
    // a target whose top significant byte has bit 7 set must still produce a sign-bit-clear mantissa
    // and decode back byte-exactly.
    let mut t = [0u8; 32];
    t[10] = 0x80;
    let bits = target_to_compact(&t).expect("a nonzero target encodes");
    assert_eq!(bits & 0x0080_0000, 0, "the encoded mantissa must never set the sign bit");
    assert_eq!(compact_to_target(bits), Some(t), "sign-normalized bits decode back to the exact target");
    // ANTI-THEATER: remove the `mantissa & 0x00800000` shift-and-grow ⇒ the max target encodes to a
    // sign-bit-set value the decoder would reject ⇒ the first assert goes RED.
}

/// The encoder is total: a zero target is rejected (unmeetable, mirroring the decoder), and even the
/// not-exactly-representable all-ones target encodes to a valid compact rather than panicking.
#[test]
fn target_to_compact_is_total() {
    assert!(target_to_compact(&[0u8; 32]).is_none(), "the zero target is unmeetable ⇒ None");
    let bits = target_to_compact(&[0xff; 32]).expect("all-ones target must encode (truncated), not panic");
    assert!(compact_to_target(bits).is_some(), "the produced bits must itself be a decodable compact");
    // ANTI-THEATER: drop the all-zero `?` early-return ⇒ target_to_compact(&[0;32]) returns Some(0) ⇒ RED.
}

// ---- data model + wire ----

/// A block carrying a PoW seal round-trips byte-stably and the seal survives decode intact.
#[test]
fn pow_seal_wire_roundtrips() {
    let b = empty_block(Some(PowSeal { bits: (20 << 24) | 0x0000_abcd, nonce: 0xDEAD_BEEF }));
    let bytes = encode_block(&b);
    let decoded = decode_block(&bytes).expect("decode a well-formed block");
    let bytes2 = encode_block(&decoded);
    assert_eq!(bytes, bytes2, "encode must be byte-stable across a round-trip");
    assert_eq!(decoded.pow, b.pow, "the PoW seal must survive decode intact");
    // ANTI-THEATER: drop the pow field from WBlock or forget the w_block/r_block conversion ⇒
    // decoded.pow is None ≠ Some ⇒ RED.
}

/// A pre-M2 block log (no `pow` field) still decodes — to `pow: None` — via the serde-default
/// contract. This is the replay/restart-compatibility guarantee (identical to the coinbase precedent).
#[test]
fn pre_m2_block_log_decodes_pow_none() {
    // A block line with no `pow` (and no `coinbase`) key at all. Since 2026-11-18 every block names its
    // chain (`chain_id` is required on the wire), so the vector carries one; the serde-default contract
    // under test is the `pow` field's. A line with no chain id no longer decodes, on purpose.
    let legacy = br#"{"chain_id":0,"height":7,"cells":[],"coords":[],"token_txs":[]}"#;
    assert!(
        decode_block(br#"{"height":7,"cells":[],"coords":[],"token_txs":[]}"#).is_err(),
        "a block that names no chain is refused"
    );
    let decoded = decode_block(legacy).expect("a pre-M2 block log must still decode");
    assert!(decoded.pow.is_none(), "a missing pow field must default to None");
    assert!(decoded.coinbase.is_none(), "the coinbase serde-default precedent still holds");
    // ANTI-THEATER: remove #[serde(default)] on WBlock.pow ⇒ this decode fails with a missing-field
    // error ⇒ RED (the persistence-divergence guard).
}

/// The domain-separated hasher and the length-prefix framer (also M2a-1 scope) are deterministic
/// and injective — the header preimage they will assemble in M2a-2 is unambiguous.
#[test]
fn pow_hash_and_put_are_deterministic_and_injective() {
    assert_eq!(hash(b"abc"), hash(b"abc"), "hash must be deterministic");
    assert_ne!(hash(b"abc"), hash(b"abd"), "distinct inputs ⇒ distinct digests");
    // Length-prefix framing must be injective: ["a"] ++ ["bc"] must not collide with ["ab"] ++ ["c"]
    // (the concatenation ambiguity an unframed encoding would allow).
    let mut a = Vec::new();
    put(&mut a, b"a");
    put(&mut a, b"bc");
    let mut b = Vec::new();
    put(&mut b, b"ab");
    put(&mut b, b"c");
    assert_ne!(a, b, "length-prefix framing must be injective (no concatenation ambiguity)");
    // ANTI-THEATER: replace `put`'s length prefix with a bare extend_from_slice ⇒ a == b ⇒ RED.
}

// ---- ASERT retarget (inc-M3-1) ----
// [u8; 32] Ord is lexicographic = big-endian numeric comparison, so `a.cmp(&b)` compares targets directly.

fn rp(interval: u64, half_life: u64) -> RetargetParams {
    // pow_limit = the easiest representable target (0x1f00ffff) — far easier than ANCHOR, so it only
    // bites the explicit clamp test, never the others.
    RetargetParams { ideal_interval: interval, half_life, pow_limit_bits: 0x1f00_ffff }
}

// target = 0x01 at byte index 8 (= 2^184): clean room to double/halve as exact powers of two.
const ANCHOR: u32 = 0x1801_0000;

/// A block exactly on schedule (observed == expected) leaves difficulty UNCHANGED, and the Phase-1 seam
/// (observed == None) does the same — the controller is inert until a clock signal exists.
#[test]
fn retarget_on_schedule_and_no_signal_are_unchanged() {
    let p = rp(100, 1000);
    assert_eq!(next_target(ANCHOR, 1, Some(100), p), Some(ANCHOR), "on-schedule (Δ=0) ⇒ unchanged");
    assert_eq!(next_target(ANCHOR, 1, None, p), Some(ANCHOR), "no clock signal ⇒ unchanged (the seam)");
    // ANTI-THEATER: drop the observed==None ⇒ anchor branch (or break the exponent-0 identity) ⇒ RED.
}

/// Faster than schedule hardens (smaller target); slower eases (larger target). Direction is the whole point.
#[test]
fn retarget_hardens_when_fast_eases_when_slow() {
    let p = rp(100, 1000);
    let anchor_t = compact_to_target(ANCHOR).unwrap();
    // height_delta 20 ⇒ expected 2000; observed 1000 (fast) ⇒ harder; observed 3000 (slow) ⇒ easier.
    let fast = compact_to_target(next_target(ANCHOR, 20, Some(1000), p).unwrap()).unwrap();
    let slow = compact_to_target(next_target(ANCHOR, 20, Some(3000), p).unwrap()).unwrap();
    assert_eq!(fast.cmp(&anchor_t), core::cmp::Ordering::Less, "faster ⇒ smaller (harder) target");
    assert_eq!(slow.cmp(&anchor_t), core::cmp::Ordering::Greater, "slower ⇒ larger (easier) target");
    // ANTI-THEATER: flip the exponent sign (neg/pos swap) ⇒ direction inverts ⇒ RED.
}

/// Exact at whole half-lives: +τ doubles the target (half difficulty), −τ halves it. frac == 0 ⇒ the cubic
/// approximation contributes nothing ⇒ these are exact powers of two.
#[test]
fn retarget_exact_at_whole_half_lives() {
    let p = rp(100, 1000);
    // +1 half-life: height_delta 1 ⇒ expected 100; observed 1100 ⇒ Δ = +τ ⇒ target ×2 (0x01 → 0x02).
    assert_eq!(next_target(ANCHOR, 1, Some(1100), p), Some(0x1802_0000), "+τ ⇒ target doubles");
    // −1 half-life: height_delta 15 ⇒ expected 1500; observed 500 ⇒ Δ = −τ ⇒ target ÷2 (0x01 → 0x0080).
    assert_eq!(next_target(ANCHOR, 15, Some(500), p), Some(0x1800_8000), "−τ ⇒ target halves");
    // ANTI-THEATER: drop the −16 net-shift offset (or the ×65536 factor scale) ⇒ magnitude wrong ⇒ RED.
}

/// Monotone in observed time: more elapsed ⇒ a target no smaller (weakly easier).
#[test]
fn retarget_is_monotone_in_observed_time() {
    let p = rp(100, 1000);
    let mut prev = [0u8; 32];
    for obs in [0u64, 500, 1000, 2000, 5000, 20_000] {
        let t = compact_to_target(next_target(ANCHOR, 10, Some(obs), p).unwrap()).unwrap();
        assert!(t.cmp(&prev) != core::cmp::Ordering::Less, "target must not shrink as observed time grows");
        prev = t;
    }
    // ANTI-THEATER: make the exponent decrease in observed ⇒ some step shrinks ⇒ RED.
}

/// A huge overshoot never returns a target easier than the floor — it clamps to pow_limit_bits (the
/// never-halt difficulty floor).
#[test]
fn retarget_clamps_to_the_pow_limit_floor() {
    let p = rp(100, 1000);
    // observed vastly exceeds expected ⇒ exponent huge positive ⇒ the target would blow past the floor.
    assert_eq!(next_target(ANCHOR, 1, Some(1_000_000), p), Some(0x1f00_ffff), "overshoot clamps to the floor");
    // ANTI-THEATER: remove the pow_limit clamp ⇒ returns an easier-than-floor target ⇒ RED.
}

/// Total: a zero half-life and a malformed anchor/floor compact are rejected (None), never a panic.
#[test]
fn retarget_is_total_on_bad_input() {
    assert_eq!(next_target(ANCHOR, 1, Some(100), rp(100, 0)), None, "τ == 0 ⇒ None (no divide-by-zero)");
    let bad_floor = RetargetParams { ideal_interval: 100, half_life: 1000, pow_limit_bits: 0 };
    assert_eq!(next_target(ANCHOR, 1, Some(100), bad_floor), None, "malformed pow_limit ⇒ None");
    assert_eq!(next_target(0, 1, Some(100), rp(100, 1000)), None, "malformed anchor ⇒ None");
    // ANTI-THEATER: unwrap the anchor/floor decode instead of `?` ⇒ panic on bad input ⇒ RED (not None).
}

// ============ Moore's-law issuance decay (moore_decay_q32) ============

const Q32: u64 = 1 << 32;

/// halflife == 0 is the INERT seam: identity multiplier 2^32 at any elapsed ⇒ issuance byte-identical.
#[test]
fn decay_off_returns_the_identity_multiplier() {
    for elapsed in [0u64, 1, 1_000_000, u64::MAX] {
        assert_eq!(moore_decay_q32(elapsed, 0), Q32, "halflife 0 ⇒ decay off (identity)");
    }
    // ANTI-THEATER: drop the halflife==0 guard ⇒ divide-by-zero panic ⇒ RED.
}

/// At genesis (elapsed 0) the decay is exactly 1.0 (= 2^32); it never exceeds 1.0 (decay is ≤ 1).
#[test]
fn decay_is_one_at_genesis_and_never_above_one() {
    assert_eq!(moore_decay_q32(0, 1_000_000), Q32, "no time elapsed ⇒ no decay");
    for elapsed in [0u64, 1, 500_000, 1_000_000, 10_000_000] {
        assert!(moore_decay_q32(elapsed, 1_000_000) <= Q32, "decay must be ≤ 1.0");
    }
    // ANTI-THEATER: remove the `if val > Q32` cap ⇒ >1 near genesis ⇒ RED (would over-mint).
}

/// Exact at whole doubling periods: k periods ⇒ 2^(−k) (the cubic only rounds the fractional part).
#[test]
fn decay_halves_each_whole_halflife() {
    let hl = 1_000_000u64;
    assert_eq!(moore_decay_q32(hl, hl), Q32 >> 1, "1 period ⇒ ½");
    assert_eq!(moore_decay_q32(2 * hl, hl), Q32 >> 2, "2 periods ⇒ ¼");
    assert_eq!(moore_decay_q32(3 * hl, hl), Q32 >> 3, "3 periods ⇒ ⅛");
    // ANTI-THEATER: key the exponent to work instead of elapsed ⇒ wrong scaling ⇒ RED.
}

/// Half a period ⇒ 1/√2 ≈ 0.7071 (fractional-exponent correctness via the shared cubic).
#[test]
fn decay_at_half_a_period_is_one_over_sqrt_two() {
    let hl = 1_000_000u64;
    let d = moore_decay_q32(hl / 2, hl);
    let expected = ((Q32 as f64) / 2f64.sqrt()) as u64; // reference only; the impl stays integer-only
    let diff = d.abs_diff(expected);
    assert!(diff < (Q32 / 1000), "½ period ⇒ ~1/√2 (got {d}, want ~{expected}, diff {diff})");
}

/// Total + fail-closed: after enough periods the multiplier floors to 0 (issuance/hash → 0 over decades),
/// never negative, never a panic.
#[test]
fn decay_saturates_to_zero_after_many_periods() {
    let hl = 1_000_000u64;
    assert_eq!(moore_decay_q32(40 * hl, hl), 0, "~40 doublings ⇒ 0");
    assert_eq!(moore_decay_q32(u64::MAX, 1), 0, "extreme elapsed ⇒ 0, no panic");
    // ANTI-THEATER: an unbounded left-shift path would panic/overflow on extreme input ⇒ RED.
}
