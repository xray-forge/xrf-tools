use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{RenderSequenceCapture, RenderViewportId};

/// Request to capture a sequence in a viewport into the directory `name` of the level viewer's sequences.
///
/// `has_sound` records the camera's sound as `sound.wav`, and `has_video` writes the frames with that sound as
/// `sequence.mp4`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct SequenceCaptureRequest {
  pub viewport: RenderViewportId,
  pub sequence: RenderSequenceCapture,
  pub name: String,
  pub has_sound: bool,
  pub has_video: bool,
}
