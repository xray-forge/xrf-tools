use serde::Serialize;

use crate::asset::XrayAsset;

/// Outcome of one reference lookup.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum XrayResolution {
  /// The reference resolved.
  Resolved {
    search_path: String,
    assets: Vec<XrayAsset>,
  },
  /// The reference did not resolve, but its fallback did.
  Substituted {
    search_path: String,
    fallback: String,
    assets: Vec<XrayAsset>,
  },
  /// Nothing resolved in any search path; `roots` lists those searched.
  Missing { roots: Vec<String> },
  /// Nothing was searched: the search has no search path, or none selects a mounted source.
  NoScope,
  /// The reference is not a valid lookup, so nothing was searched.
  Rejected { reason: String },
}

impl XrayResolution {
  /// Returns the located assets, empty unless the reference or its fallback resolved.
  pub fn get_assets(&self) -> &[XrayAsset] {
    match self {
      Self::Resolved { assets, .. } | Self::Substituted { assets, .. } => assets,
      Self::Missing { .. } | Self::NoScope | Self::Rejected { .. } => &[],
    }
  }

  /// Returns the first located asset, enough for a reference that is not a mask.
  pub fn get_asset(&self) -> Option<&XrayAsset> {
    self.get_assets().first()
  }

  /// Consumes the outcome and returns the located assets.
  pub fn into_assets(self) -> Vec<XrayAsset> {
    match self {
      Self::Resolved { assets, .. } | Self::Substituted { assets, .. } => assets,
      Self::Missing { .. } | Self::NoScope | Self::Rejected { .. } => Vec::new(),
    }
  }

  /// Consumes the outcome and returns the first located asset.
  pub fn into_asset(self) -> Option<XrayAsset> {
    self.into_assets().into_iter().next()
  }

  /// Returns the label of the search path that answered, or `None` when nothing was located.
  pub fn get_search_path(&self) -> Option<&str> {
    match self {
      Self::Resolved { search_path, .. } | Self::Substituted { search_path, .. } => Some(search_path),
      Self::Missing { .. } | Self::NoScope | Self::Rejected { .. } => None,
    }
  }

  /// Returns whether the reference or its fallback was located.
  pub fn is_located(&self) -> bool {
    !self.get_assets().is_empty()
  }
}
