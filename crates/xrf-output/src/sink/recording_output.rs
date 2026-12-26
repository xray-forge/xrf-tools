use std::fmt::Display;
use std::mem;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::output_kind::OutputKind;
use crate::output_record::OutputRecord;
use crate::sink::Output;

/// Sink that keeps every message.
#[derive(Default)]
pub struct RecordingOutput {
  records: Mutex<Vec<OutputRecord>>,
}

impl RecordingOutput {
  /// Returns the messages recorded so far, in arrival order.
  pub fn list_records(&self) -> Vec<OutputRecord> {
    self.lock().clone()
  }

  /// Returns the messages recorded so far and empties the sink.
  pub fn take_records(&self) -> Vec<OutputRecord> {
    mem::take(&mut *self.lock())
  }

  /// Locks the records, ignoring poisoning, so the messages sent before a panic stay readable.
  fn lock(&self) -> MutexGuard<'_, Vec<OutputRecord>> {
    self.records.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl Output for RecordingOutput {
  fn write(&self, kind: OutputKind, message: &dyn Display) {
    self.lock().push(OutputRecord::render(kind, message));
  }
}

#[cfg(test)]
mod tests {
  use super::{Output, RecordingOutput};
  use crate::output_kind::OutputKind;
  use crate::output_record::OutputRecord;

  #[test]
  fn retains_messages_in_arrival_order() {
    let output: RecordingOutput = RecordingOutput::default();

    output.write(OutputKind::Info, &"first");
    output.write(OutputKind::Error, &"second");

    assert_eq!(
      output.list_records(),
      vec![
        OutputRecord::new(OutputKind::Info, "first"),
        OutputRecord::new(OutputKind::Error, "second"),
      ]
    );
  }

  #[test]
  fn empties_itself_when_taken() {
    let output: RecordingOutput = RecordingOutput::default();

    output.write(OutputKind::Info, &"first");

    assert_eq!(
      output.take_records(),
      vec![OutputRecord::new(OutputKind::Info, "first")]
    );
    assert!(output.take_records().is_empty());
  }
}
