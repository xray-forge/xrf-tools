use std::task::Waker;

use crate::tail::log_entry::LogEntry;

/// Armed watch state: text to match, excluded target, waker, and the matched record until taken.
#[derive(Debug)]
pub(crate) struct LogWatchSlot {
  pub id: u64,
  pub text: String,
  pub left_out: Option<String>,
  pub waker: Waker,
  pub is_met: bool,
  pub met: Option<LogEntry>,
}
