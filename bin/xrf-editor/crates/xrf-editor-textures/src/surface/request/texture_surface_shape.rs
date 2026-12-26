use serde::{Deserialize, Serialize};

/// Body that shows a texture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TextureSurfaceShape {
  /// Flat body facing the camera, for judging the picture and its tiling.
  Plane,
  /// Curved body, whose grazing angles show a wrong tangent sign.
  Sphere,
  /// Body with edges, which shows seams and the wrap of a tiling texture.
  Cube,
}
