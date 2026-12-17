use std::fmt::{Display, Formatter, Result as FmtResult};

use serde::Serialize;

/// What traced a step's rays, as its report names it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RayTraceDevice {
  Gpu {
    /// The GPU and what it was driven through, such as `NVIDIA GeForce RTX 5080 (Vulkan)`.
    name: String,
  },
  Cpu {
    /// Why no GPU traced them where one was looked for; none where the CPU was asked for.
    fallback: Option<String>,
  },
}

impl RayTraceDevice {
  /// Why the CPU traced the rays in a GPU's place, none where it did not.
  pub fn get_fallback(&self) -> Option<&str> {
    match self {
      Self::Gpu { .. } => None,
      Self::Cpu { fallback } => fallback.as_deref(),
    }
  }
}

impl Display for RayTraceDevice {
  /// The device as a sentence names it: the GPU's name, or `the CPU`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    match self {
      Self::Gpu { name } => formatter.write_str(name),
      Self::Cpu { .. } => formatter.write_str("the CPU"),
    }
  }
}
