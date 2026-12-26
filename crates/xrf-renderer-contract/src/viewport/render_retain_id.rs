use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};

/// Number of a retain, which keeps the renderer's GPU running while no viewport draws.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct RenderRetainId(pub u32);

impl Display for RenderRetainId {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
    self.0.fmt(formatter)
  }
}
