use serde::{Deserialize, Serialize};
use xrf_material::XraySurfaceDraw;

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
  /// Returns the draw mode for this use of alpha.
  pub(crate) fn to_draw(self) -> XraySurfaceDraw {
    match self {
      Self::Ignored => XraySurfaceDraw::Opaque,
      Self::CutOut => XraySurfaceDraw::AlphaTested {
        reference: XraySurfaceDraw::DEFERRED_ALPHA_REFERENCE,
      },
      Self::Blended => XraySurfaceDraw::Blended { reference: 0 },
    }
  }
}
