use serde::{Deserialize, Serialize};

/// Availability of a DLSS feature, super resolution or ray reconstruction, on a viewport's GPU.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderDlssAvailability {
  Available,
  /// The build has no DLSS, as it was made without the `dlss` feature.
  #[default]
  Unbuilt,
  /// The GPU or its driver does not support the feature.
  Unsupported,
}
