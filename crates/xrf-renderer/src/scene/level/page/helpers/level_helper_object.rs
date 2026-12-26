use std::ops::Range;

use xrf_math::glam::Vec3;

/// Helped object of a scene: its id, style, position, wires, icons and the spawned model it marks.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelHelperObject {
  pub id: u32,
  pub kind: u32,
  pub color: [f32; 3],
  pub draw_distance: f32,
  /// Position in renderer space, which a pick of its wire returns.
  pub place: Vec3,
  /// Wires, by index among the scene's segments.
  pub segments: Range<usize>,
  /// Icons, by index among the scene's icons.
  pub icons: Range<usize>,
  /// Spawned object whose model it marks, by index among the level's spawned objects.
  pub model: Option<u32>,
  /// Whether an object motion moves it; views draw such objects separately.
  pub is_carried: bool,
}
