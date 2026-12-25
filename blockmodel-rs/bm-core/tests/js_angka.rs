//! Semantik angka JavaScript yang menentukan teks laporan.
use bm_core::js::to_fixed;

#[test]
fn to_fixed_seri_menjauhi_nol() {
    assert_eq!(to_fixed(0.0625, 3), "0.063");
    assert_eq!(to_fixed(0.25, 1), "0.3");
    assert_eq!(to_fixed(-0.0, 1), "0.0");
    assert_eq!(to_fixed(f64::NAN, 2), "NaN");
}
