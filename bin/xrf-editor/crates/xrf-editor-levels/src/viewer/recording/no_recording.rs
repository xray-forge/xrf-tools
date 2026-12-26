use xrf_editor_core::TauriResult;

use crate::viewer::recording::{RecordingOutcome, SlotRecording};

/// Recorder of the platforms other than Windows, which has no values, so the slot stays empty.
pub(crate) enum NoRecording {}

impl SlotRecording for NoRecording {
  fn get_window(&self) -> &str {
    match *self {}
  }

  fn is_ended(&self) -> bool {
    match *self {}
  }

  fn stop(self) -> TauriResult<RecordingOutcome> {
    match self {}
  }
}
