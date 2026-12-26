use serde::Serialize;

/// Number of items, or of rounds for ammo, that a drop makes before the level's multiplier. It is a line of an
/// `item_count_<difficulty>` section, `min` or `min, max`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct DropCount {
  pub min: f32,
  pub max: f32,
}
