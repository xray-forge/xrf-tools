use serde::Serialize;

use crate::asset::XrayAsset;
use crate::search::{XrayMountedEntry, XrayShadowedCopy};

/// Copy that wins an engine path, with the copies it hides.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct XrayShadowingEntry {
  /// Copy a lookup for this path reaches, with its size.
  pub entry: XrayMountedEntry,
  /// Copies no lookup reaches, in mount priority order behind the winner.
  pub shadowed: Vec<XrayShadowedCopy>,
}

impl XrayShadowingEntry {
  /// Creates an entry from the winning copy, hiding nothing yet.
  pub(crate) fn new(asset: XrayAsset, size: u64) -> Self {
    Self {
      entry: XrayMountedEntry::new(asset, size),
      shadowed: Vec::new(),
    }
  }

  /// Returns the engine identity of this entry.
  pub fn get_logical_path(&self) -> &str {
    self.entry.get_logical_path()
  }

  /// Returns the copy a lookup for this path reaches.
  pub fn get_asset(&self) -> &XrayAsset {
    &self.entry.asset
  }

  /// Returns the unpacked bytes of the winner.
  pub fn get_size(&self) -> u64 {
    self.entry.size
  }

  /// Returns whether the winner hides at least one other copy.
  pub fn is_shadowing(&self) -> bool {
    !self.shadowed.is_empty()
  }

  /// Returns the unpacked bytes of all hidden copies together.
  pub fn get_shadowed_size(&self) -> u64 {
    self.shadowed.iter().map(|copy| copy.size).sum()
  }
}
