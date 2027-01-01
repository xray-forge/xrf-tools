use serde::Serialize;
use xrf_game_definition::Definition;

use crate::scale::attitude::Attitude;

/// A level of a scale, which reaches up to where the next begins.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct RelationLevelDefinition {
  /// Least number of the level. The lowest level alone leaves it out, and takes every number below the next.
  pub from: Option<f32>,
  /// Attitude to those at this level.
  pub attitude: Attitude,
}
