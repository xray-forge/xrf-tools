use crate::compile::level_part_timing::LevelPartTiming;
use crate::compile::settled_unit::SettledUnit;
use crate::rule::AssetRefusal;

/// Result of compiling one level: its settled parts in order, what the build left out of the scene, and the timing of
/// each part.
pub(crate) struct SettledLevel<'a> {
  pub(crate) units: Vec<SettledUnit<'a>>,
  pub(crate) incomplete: Vec<AssetRefusal>,
  pub(crate) timings: Vec<LevelPartTiming>,
}
