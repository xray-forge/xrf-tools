use std::fmt::{self, Display, Formatter};

use serde::Serialize;
use xrf_game_definition::DefinitionChoice;
use xrf_game_objects::ObjectId;
use xrf_game_relations::{Attitude, Relation, RelationDefinitions, RelationPair, RelationSource, Relations};

/// Regard of one definition, or an object of it, for another, as commands, agents and the inspector show it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameRelationReading {
  /// Kind of the two definitions that decide.
  pub(crate) kind: &'static str,
  pub(crate) value: f32,
  pub(crate) level: String,
  pub(crate) attitude: Attitude,
  /// Whether a default decides, as no line names the pair.
  pub(crate) is_default: bool,
  /// Field that decides, or `None` when nothing is said.
  pub(crate) source: Option<String>,
}

impl GameRelationReading {
  /// Creates the reading of the relation that `pair` has by `definitions`, or `None` for ids of others.
  pub(crate) fn of(definitions: &RelationDefinitions, pair: RelationPair) -> Option<Self> {
    let relation: Relation<'_> = definitions.get(pair)?;
    let source: RelationSource<'_> = definitions.get_source(pair)?;

    Some(Self {
      kind: pair.get_kind(),
      value: relation.value,
      level: relation.level.name.clone(),
      attitude: relation.level.attitude,
      is_default: source.is_default(),
      source: source.describe(pair.get_kind()),
    })
  }

  /// Creates the reading of how the object `holder` regards `target`, or `None` where nothing tells.
  pub(crate) fn of_objects(relations: &Relations<'_>, holder: ObjectId, target: ObjectId) -> Option<Self> {
    Self::of(relations.definitions, relations.find_pair(holder, target)?)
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
