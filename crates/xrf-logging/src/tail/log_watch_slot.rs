use std::task::Waker;

use crate::tail::log_entry::LogEntry;

/// One armed watch as the logger keeps it: the text a record's message or target must hold, the target whose records
/// it never sees, whom to wake once one does, whether one did, and that record until its watch takes it.
#[derive(Debug)]
pub(crate) struct LogWatchSlot {
  pub id: u64,
  pub text: String,
  pub left_out: Option<String>,
  pub waker: Waker,
  pub is_met: bool,
  pub met: Option<LogEntry>,
}
