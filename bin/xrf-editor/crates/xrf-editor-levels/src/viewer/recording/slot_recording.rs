use xrf_editor_core::TauriResult;

use crate::viewer::recording::RecordingOutcome;

/// Recording a [`RecordingSlot`](crate::viewer::recording::RecordingSlot) can hold; tests implement it with a fake.
pub(crate) trait SlotRecording: Send + 'static {
  /// Returns the label of the window whose page started the recording and ends it by closing.
  fn get_window(&self) -> &str;

  /// Returns whether the recording ended by itself and is waiting to be stopped.
  fn is_ended(&self) -> bool;

  /// Stops the recording, finishes its file and returns a summary.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be finished.
  fn stop(self) -> TauriResult<RecordingOutcome>;
}
