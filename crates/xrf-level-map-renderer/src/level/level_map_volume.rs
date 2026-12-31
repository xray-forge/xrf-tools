use xrf_level_source::LevelMapArea;
use xrf_visual::VisualBounds;

/// Box around every sector of a level, in engine space: its area from above and its heights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelMapVolume {
  pub area: LevelMapArea,
  /// Lowest and highest point, in metres.
  pub bottom: f32,
  pub top: f32,
}

impl From<&VisualBounds> for LevelMapVolume {
  /// Converts bounds from the renderer's space, where `z` is negated.
  fn from(VisualBounds { bounding_box, .. }: &VisualBounds) -> Self {
    Self {
      area: LevelMapArea {
        min_x: bounding_box.min.x,
        min_z: -bounding_box.max.z,
        max_x: bounding_box.max.x,
        max_z: -bounding_box.min.z,
      },
      bottom: bounding_box.min.y,
      top: bounding_box.max.y,
    }
  }
}
