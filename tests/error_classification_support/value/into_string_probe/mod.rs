//! Ordinary test-only conversion witness; no Kernel behavior is implemented.
use std::cell::Cell;
#[cfg(test)]
mod tests;

pub(crate) struct IntoStringProbe<'a> {
    text: &'a str,
    count: &'a Cell<usize>,
}
impl<'a> IntoStringProbe<'a> {
    pub(crate) fn new(text: &'a str, count: &'a Cell<usize>) -> Self {
        Self { text, count }
    }
}
impl From<IntoStringProbe<'_>> for String {
    fn from(input: IntoStringProbe<'_>) -> Self {
        input.count.set(input.count.get() + 1);
        input.text.to_owned()
    }
}
