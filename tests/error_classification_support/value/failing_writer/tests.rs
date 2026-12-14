//! Ordinary local witness fidelity only; actual Kernel Display is checked separately.
use super::FailingWriter;
use std::{
    cell::Cell,
    fmt::{self, Write},
};
/// Role: test
/// Test size: SM
#[test]
fn construction_does_not_write_success() {
    let attempts = Cell::new(7);
    let _writer = FailingWriter::new(&attempts);
    assert_eq!(attempts.get(), 7);
}
/// Role: test
/// Test size: SM
#[test]
fn write_attempt_is_recorded_and_rejected_error() {
    let attempts = Cell::new(0);
    let mut writer = FailingWriter::new(&attempts);
    assert_eq!(writer.write_str("text"), Err(fmt::Error));
    assert_eq!(attempts.get(), 1);
    assert_eq!(writer.write_str(""), Err(fmt::Error));
    assert_eq!(attempts.get(), 2);
}
