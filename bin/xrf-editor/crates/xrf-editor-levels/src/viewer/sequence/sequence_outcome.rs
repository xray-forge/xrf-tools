use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::viewer::sequence::{SequenceSoundOutcome, SequenceVideoOutcome};

/// A written sequence: its directory, each frame's scene time in seconds in write order, the frame and flags sizes, and
/// its sound and video when asked for.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct SequenceOutcome {
  pub directory: PathBuf,
  pub times: Vec<f64>,
  pub width: u32,
  pub height: u32,
  pub flags_width: u32,
  pub flags_height: u32,
  pub sound: Option<SequenceSoundOutcome>,
  pub video: Option<SequenceVideoOutcome>,
}
