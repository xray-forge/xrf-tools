use serde::Serialize;

use crate::asset::XrayAsset;

/// Copy that wins an engine path, with its size.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct XrayMountedEntry {
  /// Copy a lookup for this path reaches.
  pub asset: XrayAsset,
  /// Unpacked bytes of the winner, as recorded or measured by its source.
  pub size: u64,
}

impl XrayMountedEntry {
  /// Creates an entry from the winning copy.
  pub(crate) fn new(asset: XrayAsset, size: u64) -> Self {
    Self { asset, size }
  }

  /// Returns the engine identity of this entry.
  pub fn get_logical_path(&self) -> &str {
    self.asset.get_logical_path().as_str()
  }
}
