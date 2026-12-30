use serde::Serialize;
use xrf_game_effects::EffectSource;
use xrf_game_objects::{EntityName, ObjectId};

/// Cause of an effect, as agents and panels show it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameEffectSourceReading {
  /// Kind of the cause: `item` or `command`.
  pub(crate) source: &'static str,
  /// Id of the item used, kept once a spent item is gone; null for another cause.
  pub(crate) item_id: Option<u64>,
  /// Entity of the item used; null for another cause.
  pub(crate) item_entity: Option<String>,
}

impl GameEffectSourceReading {
  /// Creates the reading of `source`.
  pub(crate) fn of(source: &EffectSource) -> Self {
    let (source, item): (&'static str, Option<(ObjectId, &EntityName)>) = match source {
      EffectSource::Item { item, entity } => ("item", Some((*item, entity))),
      EffectSource::Command => ("command", None),
    };

    Self {
      source,
      item_id: item.map(|(id, _)| id.get_raw()),
      item_entity: item.map(|(_, entity)| String::from(entity.as_str())),
    }
  }

  /// Describes the cause, as `item 812 vodka` or `command`.
  pub(crate) fn describe(&self) -> String {
    match (self.item_id, &self.item_entity) {
      (Some(id), Some(entity)) => format!("item {id} {entity}"),
      _ => String::from(self.source),
    }
  }
}
