use crate::compile::level_part_timing::LevelPartTiming;
use crate::compile::settled_unit::SettledUnit;
use crate::rule::AssetRefusal;

/// What a compile made of one level: each of its parts settled, in order, what its build left out of the scene, and
/// when each part settled and how long it took.
pub(crate) struct SettledLevel<'a> {
  pub(crate) units: Vec<SettledUnit<'a>>,
  pub(crate) incomplete: Vec<AssetRefusal>,
  pub(crate) timings: Vec<LevelPartTiming>,
}
