use crate::span::JobSpan;

/// A closed span and its place among its record's spans as they opened, which tells apart two the clock started at once.
#[derive(Debug)]
pub(crate) struct RecordedSpan {
  pub opened: u64,
  pub span: JobSpan,
}
