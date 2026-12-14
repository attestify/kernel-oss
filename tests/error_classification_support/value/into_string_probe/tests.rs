//! Ordinary local witness fidelity only; no Kernel target is claimed.
use super::IntoStringProbe;
use std::cell::Cell;

/// Role: test
/// Test size: SM
#[test]
fn construction_does_not_convert_success() {
    let count = Cell::new(7);
    let _input = IntoStringProbe::new("text", &count);
    assert_eq!(count.get(), 7);
}
/// Role: test
/// Test size: SM
#[test]
fn conversion_returns_exact_owned_text_and_counts_once_success() {
    let count = Cell::new(0);
    for text in ["", " a ", "é"] {
        let before = count.get();
        let actual: String = IntoStringProbe::new(text, &count).into();
        assert_eq!(actual, text);
        assert_eq!(count.get(), before + 1);
    }
}
