use serde::{Deserialize, Serialize};
use xrf_renderer_contract::{RenderSequenceCapture, RenderViewportId};

/// A sequence asked of a viewport: `name` is its directory among the level viewer's sequences, `has_sound` records what
/// the camera hears as `sound.wav`, and `has_video` writes the frames with that sound as `sequence.mp4`.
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
