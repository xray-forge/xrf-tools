use serde::{Deserialize, Serialize};

/// Output device of the system.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDeviceDescription {
  /// Id of the device, stable across runs.
  pub id: String,
  pub name: String,
  /// Whether this is the system's current default device.
  pub is_default: bool,
}
