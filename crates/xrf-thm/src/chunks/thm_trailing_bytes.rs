use serde::{Deserialize, Serialize};

/// Bytes a chunk holds past its known fields, which no engine reads, kept to write the file back unchanged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThmTrailingBytes {
  /// Id of the chunk they belong to.
  pub id: u32,
  /// Bytes exactly as stored.
  pub data: Vec<u8>,
}
