use serde::Serialize;

use crate::asset::XrayAsset;

/// Copy of an engine path that no lookup reaches, with its size.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct XrayShadowedCopy {
  /// Copy no lookup reaches.
  pub asset: XrayAsset,
  /// Unpacked bytes of this copy, as recorded or measured by its source.
  pub size: u64,
}

impl XrayShadowedCopy {
  pub(crate) fn new(asset: XrayAsset, size: u64) -> Self {
    Self { asset, size }
  }
}
