use std::collections::VecDeque;

use xrf_logging::LogRecord;

/// The newest records kept within a count of lines, each whole: a record that would take the kept past the count lets
/// the oldest go, counted, though the newest record is always kept however many lines it takes.
pub(crate) struct GameLogTail {
  /// The lines the kept records may take.
  most_lines: usize,
  /// The records kept, oldest first.
  records: VecDeque<LogRecord>,
  /// The lines the kept records take.
  lines: usize,
  /// Records let go for newer ones.
  left_out: usize,
}

impl GameLogTail {
  /// A tail keeping records within `most_lines`.
  pub(crate) fn new(most_lines: usize) -> Self {
    Self {
      most_lines,
      records: VecDeque::new(),
      lines: 0,
      left_out: 0,
    }
  }

  /// Keeps `record`, letting the oldest go while the kept run past the count.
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

  /// The records kept, oldest first.
  pub(crate) fn get_records(&self) -> &VecDeque<LogRecord> {
    &self.records
  }

  /// How many records were let go for newer ones.
  pub(crate) fn count_left_out(&self) -> usize {
    self.left_out
  }
}
