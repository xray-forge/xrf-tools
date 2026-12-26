use crate::span::JobSpan;

/// Closed span with its opening order, which sorts spans started at the same clock reading.
#[derive(Debug)]
pub(crate) struct RecordedSpan {
  pub opened: u64,
  pub span: JobSpan,
}
