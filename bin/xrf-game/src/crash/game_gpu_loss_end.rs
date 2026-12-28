use serde::{Deserialize, Serialize};

/// End of the loss of a GPU.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameGpuLossEnd {
  /// The renderer can draw again, `milliseconds` after the loss.
  Restarted { milliseconds: u64 },
  /// The renderer cannot start for `reason` so far. It keeps trying.
  Failed { reason: String },
}
