use std::collections::VecDeque;

use xrf_logging::LogRecord;

/// Newest whole records within a line budget: adding one past the budget drops and counts the oldest, though the newest
/// record is always kept.
pub(crate) struct GameLogTail {
  /// Line budget.
  most_lines: usize,
  /// Kept records, oldest first.
  records: VecDeque<LogRecord>,
  /// Lines the kept records take.
  lines: usize,
  /// Records dropped for newer ones.
  left_out: usize,
}

impl GameLogTail {
  /// Creates a tail with budget `most_lines`.
  pub(crate) fn new(most_lines: usize) -> Self {
    Self {
      most_lines,
      records: VecDeque::new(),
      lines: 0,
      left_out: 0,
    }
  }

  /// Keeps `record`, dropping the oldest while over budget.
  pub(crate) fn keep(&mut self, record: LogRecord) {
    self.lines += record.count_lines();
    self.records.push_back(record);

    while self.lines > self.most_lines && self.records.len() > 1 {
      if let Some(oldest) = self.records.pop_front() {
        self.lines -= oldest.count_lines();
        self.left_out += 1;
      }
    }
  }

  /// Returns kept records, oldest first.
  pub(crate) fn get_records(&self) -> &VecDeque<LogRecord> {
    &self.records
  }

  /// Returns the number of records dropped for newer ones.
  pub(crate) fn count_left_out(&self) -> usize {
    self.left_out
  }
}
