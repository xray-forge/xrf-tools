use std::task::Waker;

use crate::tail::log_entry::LogEntry;

/// State of an armed watch: the text to match, the skipped target, the waker, and the matched record until taken.
#[derive(Debug)]
pub(crate) struct LogWatchSlot {
  pub id: u64,
  pub text: String,
  pub left_out: Option<String>,
  pub waker: Waker,
  pub is_met: bool,
  pub met: Option<LogEntry>,
}
