use serde::Serialize;

use crate::data::visual::geometry::visual_section::VisualSection;

/// One packed detail model of a level's library.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailsModel {
  /// Texture named by the library.
  pub texture: String,
  /// Whether the wind moves the model: the `DO_NO_WAVING` flag is not set.
  pub is_waving: bool,
  /// Planting scale range as stored; the engine narrows it to half the minimum and 0.9 of the maximum.
  pub min_scale: f32,
  pub max_scale: f32,
  /// Height of the bounding box, which a waving vertex's height is divided by.
  pub height: f32,
  /// Radius of the sphere around the bounding box, used for the distance cull.
  pub radius: f32,
  /// Three floats per vertex, in renderer space.
  pub positions: VisualSection,
  /// Two floats per vertex.
  pub uvs: VisualSection,
  /// 16-bit indices in renderer winding.
  pub indices: VisualSection,
}
