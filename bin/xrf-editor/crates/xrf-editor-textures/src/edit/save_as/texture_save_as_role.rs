use serde::Serialize;
use xrf_material_xray_import::XrayBumpNaming;
use xrf_vfs::XrayAssetType;

/// Role of one file in a copied texture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TextureSaveAsRole {
  /// `.dds` with the pixels.
  Texture,
  /// `.thm` descriptor, written as edited.
  Descriptor,
  /// `_bump.dds` from the bump generator.
  Bump,
  /// `_bump#.dds` beside the bump.
  Companion,
  /// `.thm` of the bump, read by an SDK rebuild of the pair.
  BumpDescriptor,
}

impl TextureSaveAsRole {
  /// Every role in write order, the descriptor after its texture.
  pub(crate) const ALL: [Self; 5] = [
    Self::Texture,
    Self::Descriptor,
    Self::Bump,
    Self::Companion,
    Self::BumpDescriptor,
  ];

  /// Returns whether the role belongs to the bump map.
  pub(crate) const fn is_bump(self) -> bool {
    matches!(self, Self::Bump | Self::Companion | Self::BumpDescriptor)
  }

  pub(crate) const fn get_asset_type(self) -> XrayAssetType {
    match self {
      Self::Texture | Self::Bump | Self::Companion => XrayAssetType::Dds,
      Self::Descriptor | Self::BumpDescriptor => XrayAssetType::Thm,
    }
  }

  /// Returns the name of this file for `texture`, by the SDK's naming of bump pairs.
  pub(crate) fn name_for(self, texture: &str) -> String {
    match self {
      Self::Texture | Self::Descriptor => texture.to_owned(),
      Self::Bump | Self::BumpDescriptor => XrayBumpNaming::bump_of(texture),
      Self::Companion => XrayBumpNaming::companion_of(&XrayBumpNaming::bump_of(texture)),
    }
  }
}
