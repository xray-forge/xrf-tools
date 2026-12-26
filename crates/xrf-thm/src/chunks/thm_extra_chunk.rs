use serde::{Deserialize, Serialize};

/// Chunk the reader did not take into a field, written back as it was read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThmExtraChunk {
  /// Chunk id as stored.
  pub id: u32,
  /// Payload exactly as stored.
  pub data: Vec<u8>,
}
