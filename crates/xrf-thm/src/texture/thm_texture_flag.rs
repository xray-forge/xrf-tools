use serde::{Deserialize, Serialize};

/// Named bit of the texture param flag word (`ETextureParams.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThmTextureFlag {
  GenerateMipMaps,
  BinaryAlpha,
  AlphaBorder,
  ColorBorder,
  FadeToColor,
  FadeToAlpha,
  DitherColor,
  DitherEachMipLevel,
  DiffuseDetail,
  ImplicitLighted,
  HasAlpha,
  BumpDetail,
}

impl ThmTextureFlag {
  /// Every flag the SDK names, in bit order.
  pub const NAMED: [Self; 12] = [
    Self::GenerateMipMaps,
    Self::BinaryAlpha,
    Self::AlphaBorder,
    Self::ColorBorder,
    Self::FadeToColor,
    Self::FadeToAlpha,
    Self::DitherColor,
    Self::DitherEachMipLevel,
    Self::DiffuseDetail,
    Self::ImplicitLighted,
    Self::HasAlpha,
    Self::BumpDetail,
  ];

  /// Returns the bit of this flag in the flag word.
  pub const fn bit(self) -> u32 {
    match self {
      Self::GenerateMipMaps => 1 << 0,
      Self::BinaryAlpha => 1 << 1,
      Self::AlphaBorder => 1 << 4,
      Self::ColorBorder => 1 << 5,
      Self::FadeToColor => 1 << 6,
      Self::FadeToAlpha => 1 << 7,
      Self::DitherColor => 1 << 8,
      Self::DitherEachMipLevel => 1 << 9,
      Self::DiffuseDetail => 1 << 23,
      Self::ImplicitLighted => 1 << 24,
      Self::HasAlpha => 1 << 25,
      Self::BumpDetail => 1 << 26,
    }
  }

  /// Returns the SDK's identifier for the flag.
  pub const fn label(self) -> &'static str {
    match self {
      Self::GenerateMipMaps => "flGenerateMipMaps",
      Self::BinaryAlpha => "flBinaryAlpha",
      Self::AlphaBorder => "flAlphaBorder",
      Self::ColorBorder => "flColorBorder",
      Self::FadeToColor => "flFadeToColor",
      Self::FadeToAlpha => "flFadeToAlpha",
      Self::DitherColor => "flDitherColor",
      Self::DitherEachMipLevel => "flDitherEachMIPLevel",
      Self::DiffuseDetail => "flDiffuseDetail",
      Self::ImplicitLighted => "flImplicitLighted",
      Self::HasAlpha => "flHasAlpha",
      Self::BumpDetail => "flBumpDetail",
    }
  }
}
