use std::sync::Arc;

use crate::output_options::OutputOptions;
use crate::sequence::OutputSequence;
use crate::sink::RecordingOutput;

/// Reserved position of one unit of work in an [`OutputSequence`].
pub struct OutputSlot<'sequence> {
  pub(crate) sequence: &'sequence OutputSequence,
  pub(crate) index: usize,
  pub(crate) output: OutputOptions,
  pub(crate) recorder: Arc<RecordingOutput>,
}

impl OutputSlot<'_> {
  /// Returns the options this position's work writes to, at the sequence's verbosity.
  pub fn get_output(&self) -> &OutputOptions {
    &self.output
  }
}

impl Drop for OutputSlot<'_> {
  fn drop(&mut self) {
    self.sequence.commit(self.index, self.recorder.take_records());
  }
}
