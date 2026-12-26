use serde::{Deserialize, Serialize};

/// Whether this machine can record a viewport, and the reason when it cannot, such as a missing Media Foundation.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecordingAvailability {
  pub is_available: bool,
  pub reason: Option<String>,
}
