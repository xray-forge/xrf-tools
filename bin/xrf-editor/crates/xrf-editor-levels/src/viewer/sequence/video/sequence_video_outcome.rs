use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Summary of a sequence's written video: its file, frames, duration in seconds, size, and the name of the H.264
/// encoder.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct SequenceVideoOutcome {
  pub file: PathBuf,
  pub frames: u32,
  pub duration: f64,
  pub width: u32,
  pub height: u32,
  pub encoder: String,
}
