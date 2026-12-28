use serde::{Deserialize, Serialize};

/// Input of an evaluation function.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EfdVariable {
  /// Number of discrete values the input is bucketed into.
  pub range: u32,
  /// Function type of the function that supplies the value.
  pub kind: u32,
}

impl EfdVariable {
  /// Bytes one variable occupies across its two arrays.
  pub const SERIALIZED_SIZE: u64 = 4 + 4;
}
