use crate::tail::log_entry::LogEntry;

/// What a tail held when it was taken: the records kept since the last take, oldest first, and how many it let go
/// meanwhile because more came than it holds.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LogTaken {
  pub entries: Vec<LogEntry>,
  pub dropped: usize,
}
