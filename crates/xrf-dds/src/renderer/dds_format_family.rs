use ddsfile::DxgiFormat;

/// Family of a layout, by which each renderer's support is decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DdsFormatFamily {
  /// Block formats D3DX9 knows: BC1 to BC3, which are DXT1 to DXT5.
  LegacyBlockCompressed,
  /// Block formats newer than D3DX9: BC4 to BC7.
  ModernBlockCompressed,
  /// Uncompressed layouts that textures of this era use.
  Uncompressed,
}

impl DdsFormatFamily {
  /// Returns the family of `format`, or `None` for a layout outside all three.
  pub(crate) const fn of(format: DxgiFormat) -> Option<Self> {
    match format {
      DxgiFormat::BC1_UNorm
      | DxgiFormat::BC1_UNorm_sRGB
      | DxgiFormat::BC2_UNorm
      | DxgiFormat::BC2_UNorm_sRGB
      | DxgiFormat::BC3_UNorm
      | DxgiFormat::BC3_UNorm_sRGB => Some(Self::LegacyBlockCompressed),
      DxgiFormat::BC4_UNorm
      | DxgiFormat::BC4_SNorm
      | DxgiFormat::BC5_UNorm
      | DxgiFormat::BC5_SNorm
      | DxgiFormat::BC6H_UF16
      | DxgiFormat::BC6H_SF16
      | DxgiFormat::BC7_UNorm
      | DxgiFormat::BC7_UNorm_sRGB => Some(Self::ModernBlockCompressed),
      DxgiFormat::R8G8B8A8_UNorm
      | DxgiFormat::R8G8B8A8_UNorm_sRGB
      | DxgiFormat::B8G8R8A8_UNorm
      | DxgiFormat::B8G8R8A8_UNorm_sRGB
      | DxgiFormat::B8G8R8X8_UNorm
      | DxgiFormat::B5G6R5_UNorm
      | DxgiFormat::B5G5R5A1_UNorm
      | DxgiFormat::B4G4R4A4_UNorm
      | DxgiFormat::A8_UNorm
      | DxgiFormat::R8_UNorm
      | DxgiFormat::R8G8_UNorm => Some(Self::Uncompressed),
      _ => None,
    }
  }
}
