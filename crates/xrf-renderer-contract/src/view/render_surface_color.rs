use serde::{Deserialize, Serialize};

/// Source of the surfaces' albedo colour.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderSurfaceColor {
  /// The surface's own textures.
  #[default]
  Textured,
  /// One grey for every surface, which shows shape and light alone.
  Clay,
  /// A tint of the surface's shader table entry, which tells neighbouring surfaces apart.
  Shader,
}
