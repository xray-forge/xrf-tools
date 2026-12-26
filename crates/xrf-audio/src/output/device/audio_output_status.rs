use serde::{Deserialize, Serialize};

/// Current state of the output.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioOutputStatus {
  /// Name of the playing device, or `None` while none could be opened.
  pub device_name: Option<String>,
  pub sample_rate: u32,
  pub channels: u16,
  /// Whether the system default plays because the chosen device is missing.
  pub is_fallback: bool,
  /// Reason no device plays, or `None` while one does.
  pub failure: Option<String>,
}
