use crate::tail::log_entry::LogEntry;

/// Tail contents at a take: records since the last take, oldest first, and how many were dropped.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LogTaken {
  pub entries: Vec<LogEntry>,
  pub dropped: usize,
}
