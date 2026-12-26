use serde::{Deserialize, Serialize};
use xrf_vfs::XrayRoots;

use crate::describe::TextureSource;
use crate::surface::{TextureSurfaceAlpha, TextureSurfaceShape};

/// Request to show a texture on a body.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesShowRequest {
  pub source: TextureSource,
  /// Roots the texture is resolved in.
  pub roots: XrayRoots,
  pub shape: TextureSurfaceShape,
  /// Number of times the texture repeats across the body, to reveal tiling seams.
  pub tiling: f32,
  pub alpha: TextureSurfaceAlpha,
  /// Width of the texture divided by its height, applied to the plane.
  pub aspect: f32,
}
