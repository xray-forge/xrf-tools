use serde::Serialize;

/// How many of an item a drop makes, before the level's multiplier: items, or rounds for ammo (a line of an
/// `item_count_<difficulty>` section, `min` or `min, max`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct DropCount {
  pub min: f32,
  pub max: f32,
}
