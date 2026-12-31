use serde::{Deserialize, Serialize};

/// Container in which a field holds a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GamePartContainer {
  /// As one part, or the part is the definition itself.
  Single,
  /// As the records of a list, each under its number from 1.
  List,
  /// As the parts of a map, each under a name of its own.
  Map,
}
