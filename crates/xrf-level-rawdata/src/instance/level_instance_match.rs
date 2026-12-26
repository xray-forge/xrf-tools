use crate::instance::level_instance_claim::LevelInstanceClaim;
use crate::instance::level_instance_fit::LevelInstanceFit;

/// Library object found placed in a level's static geometry.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelInstanceMatch {
  /// Index of the object in the list searched.
  pub(crate) object: usize,
  pub(crate) fit: LevelInstanceFit,
  /// Share of the object's rendered area found in the level, from 0 to 1.
  pub(crate) coverage: f64,
  /// Root mean square distance, in metres, between the placed corners and the level's.
  pub(crate) error: f64,
  /// Level triangles the placement takes, sorted.
  pub(crate) claimed: Vec<LevelInstanceClaim>,
}
