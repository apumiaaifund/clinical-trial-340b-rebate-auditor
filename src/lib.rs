#![forbid(unsafe_code)]
pub fn audit_340b_rebate(wac_c: i128, ceiling_340b_c: i128, units: i128, paid_rebate_c: i128) -> Option<(i128, i128, bool)> {
    if wac_c <= 0 || ceiling_340b_c < 0 || ceiling_340b_c > wac_c || units <= 0 || paid_rebate_c < 0 { return None; }
    let expected_rebate = (wac_c - ceiling_340b_c) * units;
    let underpayment = (expected_rebate - paid_rebate_c).max(0);
    Some((expected_rebate, underpayment, underpayment == 0))
}
#[cfg(test)]
mod tests { use super::*; #[test] fn t() { assert_eq!(audit_340b_rebate(50_000, 12_500, 100, 3_750_000), Some((3_750_000, 0, true))); } }
