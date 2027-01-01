use std::fmt::{self, Display, Formatter};

use xrf_game_definition::DefinitionChoice;
use xrf_game_relations::{Attitude, Relation};

/// How one definition regards another, as the `relations` commands show it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameRelationReading {
  pub(crate) value: f32,
  pub(crate) level: String,
  pub(crate) attitude: Attitude,
  /// Whether a default decides, as no line names the pair.
  pub(crate) is_default: bool,
  /// Field that decides, or `None` when nothing is said.
  pub(crate) source: Option<String>,
}

impl GameRelationReading {
  /// Creates the reading of `relation` between two definitions of `kind`.
  pub(crate) fn new(relation: &Relation<'_>, kind: &str) -> Self {
    Self {
      value: relation.value,
      level: relation.level.name.clone(),
      attitude: relation.level.attitude,
      is_default: relation.source.is_default(),
      source: relation.source.describe(kind),
    }
  }

  /// Describes the field that decides, and whether it is a default.
  pub(crate) fn describe_source(&self) -> String {
    match &self.source {
      Some(source) if self.is_default => format!("by default, {source}"),
      Some(source) => format!("by {source}"),
      None => String::from("as no field decides"),
    }
  }
}

impl Display for GameRelationReading {
  /// Writes the number, the level and the attitude, as `-5000 enemy (hostile)`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "{} {} ({})",
      self.value,
      self.level,
      self.attitude.get_name()
    )
  }
}
