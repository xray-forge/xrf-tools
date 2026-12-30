use std::fmt::{Display, Formatter, Result as FmtResult};

use serde::Serialize;

/// Device that traced a step's rays, for reports.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RayTraceDevice {
  Gpu {
    /// GPU and graphics API, such as `NVIDIA GeForce RTX 5080 (Vulkan)`.
    name: String,
  },
  Cpu {
    /// Reason no GPU traced the rays, absent when the CPU was requested.
    fallback: Option<String>,
  },
}

impl RayTraceDevice {
  /// Returns the reason the CPU replaced a GPU, or `None` when it did not.
  pub fn get_fallback(&self) -> Option<&str> {
    match self {
      Self::Gpu { .. } => None,
      Self::Cpu { fallback } => fallback.as_deref(),
    }
  }
}

impl Display for RayTraceDevice {
  /// Writes the GPU's name, or `the CPU`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    match self {
      Self::Gpu { name } => formatter.write_str(name),
      Self::Cpu { .. } => formatter.write_str("the CPU"),
    }
  }
}
