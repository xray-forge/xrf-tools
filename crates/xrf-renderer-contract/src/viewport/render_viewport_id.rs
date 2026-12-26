use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};

/// Number of a viewport, given by the renderer when it is attached.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct RenderViewportId(pub u32);

impl Display for RenderViewportId {
  /// Writes the number alone.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
    self.0.fmt(formatter)
  }
}
