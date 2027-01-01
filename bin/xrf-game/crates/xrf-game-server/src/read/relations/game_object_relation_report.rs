use serde::Serialize;

use crate::read::relations::game_object_relation_subject::GameObjectRelationSubject;
use crate::read::relations::game_relation_reading::GameRelationReading;

/// Regard of two objects for each other.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameObjectRelationReport {
  pub(crate) object: GameObjectRelationSubject,
  pub(crate) other: GameObjectRelationSubject,
  /// Regard of `object` for `other`; `None` where nothing tells.
  pub(crate) to_other: Option<GameRelationReading>,
  /// Regard of `other` for `object`.
  pub(crate) from_other: Option<GameRelationReading>,
}

impl GameObjectRelationReport {
  /// Describes the two objects, then a line for each way with what decides it.
  pub(crate) fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = vec![self.object.describe()];

    if self.object.id == self.other.id {
      lines.push(format!(
        "regards its own: {}",
        Self::describe_regard(self.to_other.as_ref())
      ));

      return lines;
    }

    lines.extend([
      self.other.describe(),
      format!(
        "{} regards {}: {}",
        self.object.name,
        self.other.name,
        Self::describe_regard(self.to_other.as_ref())
      ),
      format!(
        "{} regards {}: {}",
        self.other.name,
        self.object.name,
        Self::describe_regard(self.from_other.as_ref())
      ),
    ]);

    lines
  }

  /// Describes `reading` with the field that decides it, or that nothing tells.
  pub(crate) fn describe_regard(reading: Option<&GameRelationReading>) -> String {
    reading.map_or_else(
      || String::from("nothing tells, without a faction or a species for both"),
      |reading| format!("{reading}, {}", reading.describe_source()),
    )
  }
}
