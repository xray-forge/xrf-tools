use std::fmt::{Display, Formatter};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Id of one opening, allocated by the caller before dispatch so a pending opening can also be closed.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SessionId(Uuid);

impl SessionId {
  /// Generates a new id, for a native host; the editor page sends its own.
  pub fn generate() -> Self {
    Self(Uuid::new_v4())
  }
}

impl Display for SessionId {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
    self.0.fmt(formatter)
  }
}

impl FromStr for SessionId {
  type Err = uuid::Error;

  fn from_str(value: &str) -> Result<Self, Self::Err> {
    value.parse().map(Self)
  }
}
