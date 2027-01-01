use serde::Serialize;

use crate::scale::attitude::Attitude;

/// Level that the number of a relation falls into, such as `enemy`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RelationLevel {
  pub name: String,
  /// Least number of the level, or `None` for the lowest level.
  pub from: Option<f32>,
  pub attitude: Attitude,
}
