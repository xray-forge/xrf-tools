use serde::{Deserialize, Serialize};
use xrf_material::MaterialBlend;
use xrf_material_xray_import::XraySurfaceDraw;

/// Use of a texture's alpha, after the engine's three kinds of shader.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TextureSurfaceAlpha {
  /// Alpha not read, as in the plain deferred base shader.
  Ignored,
  /// Alpha clipped against `def_aref`, as in every `_aref` shader.
  CutOut,
  /// Alpha blended over the background, which the deferred pass never does.
  Blended,
}

impl TextureSurfaceAlpha {
  /// Returns the blend of a material that uses alpha so.
  pub(crate) fn to_blend(self) -> MaterialBlend {
    match self {
      Self::Ignored => MaterialBlend::Opaque,
      Self::CutOut => MaterialBlend::Masked {
        cutoff: XraySurfaceDraw::DEFERRED_CUTOFF,
      },
      Self::Blended => MaterialBlend::Alpha { cutoff: 0.0 },
    }
  }
}
