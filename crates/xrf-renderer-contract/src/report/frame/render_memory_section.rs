use serde::{Deserialize, Serialize};

/// GPU memory allocated under one resource name.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderMemorySection {
  /// Name of the resources without its trailing number; "Other" sums up all but the largest.
  pub name: String,
  pub bytes: u64,
  pub count: u32,
}
