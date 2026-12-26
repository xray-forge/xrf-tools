use serde::{Deserialize, Serialize};

/// Progress of a running recording, sent a few times a second.
///
/// It has the seconds and frames written since the first frame, and the frames and sound blocks dropped when the
/// recorder fell behind. `ended` is the reason when the recording ends by itself.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecordingProgress {
  pub elapsed: f64,
  pub frames: u32,
  pub dropped_frames: u64,
  pub dropped_sound: u64,
  pub ended: Option<String>,
}
