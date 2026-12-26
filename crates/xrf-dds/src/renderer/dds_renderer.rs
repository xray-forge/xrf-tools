use ddsfile::{D3DFormat, DxgiFormat};

use crate::renderer::dds_format_family::DdsFormatFamily;
use crate::renderer::dds_format_support::DdsFormatSupport;

/// Renderer path of the engine that loads textures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DdsRenderer {
  Dx9,
  Dx11,
  OpenGl,
}

impl DdsRenderer {
  pub const ALL: [Self; 3] = [Self::Dx9, Self::Dx11, Self::OpenGl];

  /// Returns the short display name of the path.
  pub const fn label(self) -> &'static str {
    match self {
      Self::Dx9 => "DX9",
      Self::Dx11 => "DX11",
      Self::OpenGl => "GL",
    }
  }

  /// Returns whether this renderer loads a texture stored in `format`.
  ///
  /// DX11 loads what DirectXTex parses and the device supports: every block-compressed family and the uncompressed
  /// layouts. DX9 loads through `D3DXCreateTextureFromFileInMemoryEx`, and D3DX9 predates BC4 to BC7, so it refuses
  /// them. GL was never checked and is always [`DdsFormatSupport::Unverified`].
  pub const fn supports(self, format: DxgiFormat) -> DdsFormatSupport {
    match (self, DdsFormatFamily::of(format)) {
      (Self::OpenGl, _) => DdsFormatSupport::Unverified,
      (Self::Dx11, Some(_)) => DdsFormatSupport::Supported,
      (Self::Dx11, None) => DdsFormatSupport::Unverified,
      (Self::Dx9, Some(DdsFormatFamily::LegacyBlockCompressed | DdsFormatFamily::Uncompressed)) => {
        DdsFormatSupport::Supported
      }
      (Self::Dx9, _) => DdsFormatSupport::Unsupported,
    }
  }

  /// Returns whether this renderer loads a texture whose header names a legacy D3D9 format.
  ///
  /// DX9 loads all of them. DX11 is known to load the DXT formats (BC1 to BC3); DirectXTex converts many of the others
  /// on load, but which ones is unverified.
  pub const fn supports_d3d(self, format: D3DFormat) -> DdsFormatSupport {
    match self {
      Self::OpenGl => DdsFormatSupport::Unverified,
      Self::Dx9 => DdsFormatSupport::Supported,
      Self::Dx11 => match format {
        D3DFormat::DXT1 | D3DFormat::DXT2 | D3DFormat::DXT3 | D3DFormat::DXT4 | D3DFormat::DXT5 => {
          DdsFormatSupport::Supported
        }
        _ => DdsFormatSupport::Unverified,
      },
    }
  }
}

#[cfg(test)]
mod tests {
  use ddsfile::DxgiFormat;

  use super::DdsRenderer;
  use crate::renderer::dds_format_support::DdsFormatSupport;

  #[test]
  fn each_path_answers_by_the_family_a_layout_belongs_to() {
    // One layout of each family, and one outside all three, which only DX9 is known to refuse.
    let answers = |format: DxgiFormat| DdsRenderer::ALL.map(|renderer| renderer.supports(format));

    assert_eq!(
      answers(DxgiFormat::BC3_UNorm),
      [
        DdsFormatSupport::Supported,
        DdsFormatSupport::Supported,
        DdsFormatSupport::Unverified
      ]
    );
    assert_eq!(
      answers(DxgiFormat::BC5_UNorm),
      [
        DdsFormatSupport::Unsupported,
        DdsFormatSupport::Supported,
        DdsFormatSupport::Unverified
      ]
    );
    assert_eq!(
      answers(DxgiFormat::B5G6R5_UNorm),
      [
        DdsFormatSupport::Supported,
        DdsFormatSupport::Supported,
        DdsFormatSupport::Unverified
      ]
    );
    assert_eq!(
      answers(DxgiFormat::R16G16_Float),
      [
        DdsFormatSupport::Unsupported,
        DdsFormatSupport::Unverified,
        DdsFormatSupport::Unverified
      ]
    );
  }
}
