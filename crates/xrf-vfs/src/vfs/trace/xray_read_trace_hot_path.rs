use serde::{Deserialize, Serialize};

/// Path among the most read, with its reads and bytes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayReadTraceHotPath {
  pub path: String,
  pub reads: u64,
  pub bytes: u64,
}
