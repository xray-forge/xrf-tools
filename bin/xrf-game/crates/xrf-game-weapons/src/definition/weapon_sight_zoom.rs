use serde::Serialize;
use xrf_game_definition::Definition;

/// Zoom of a sight, from its magnification down to a lesser one.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponSightZoom {
  /// Magnification of the sight zoomed out, below its greatest.
  #[field(min = 1)]
  pub least_magnification: f32,
  /// Number of steps from the greatest magnification to the least.
  #[field(default = 3, min = 1)]
  pub steps: u8,
}
