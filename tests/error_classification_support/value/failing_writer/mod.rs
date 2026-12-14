//! Ordinary test-only formatter witness; retains no output and calls no Kernel.
use std::{cell::Cell, fmt};
#[cfg(test)]
mod tests;

pub(crate) struct FailingWriter<'a> {
    attempts: &'a Cell<usize>,
}
impl<'a> FailingWriter<'a> {
    pub(crate) fn new(attempts: &'a Cell<usize>) -> Self {
        Self { attempts }
    }
}
impl fmt::Write for FailingWriter<'_> {
    fn write_str(&mut self, _text: &str) -> fmt::Result {
        self.attempts.set(self.attempts.get() + 1);
        Err(fmt::Error)
    }
}
