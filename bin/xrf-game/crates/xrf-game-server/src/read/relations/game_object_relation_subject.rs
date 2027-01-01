use serde::Serialize;
use xrf_game_objects::ObjectId;
use xrf_game_relations::Relations;

use crate::read::game_id_number::GameIdNumber;

/// One of two objects whose relations are read, with what decides them.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameObjectRelationSubject {
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub(crate) id: ObjectId,
  pub(crate) name: String,
  /// Faction of a person or a squad; `None` for any other.
  pub(crate) faction: Option<String>,
  /// Species of a creature; `None` for any other.
  pub(crate) species: Option<String>,
}

impl GameObjectRelationSubject {
  /// Creates the subject of object `id`; `None` when there is none.
  pub(crate) fn of(relations: &Relations<'_>, id: ObjectId) -> Option<Self> {
    Some(Self {
      id,
      name: relations.objects.get_records().get(id)?.name.clone(),
      faction: relations.get_faction_name(id).map(String::from),
      species: relations.get_species_name(id).map(String::from),
    })
  }

  /// Describes the object by id and name, with its faction and its species.
  pub(crate) fn describe(&self) -> String {
    format!(
      "{} {}: {}",
      self.id,
      self.name,
      Self::describe_kinds(self.faction.as_deref(), self.species.as_deref())
    )
  }

  /// Describes the `faction` and the `species` of one object.
  pub(crate) fn describe_kinds(faction: Option<&str>, species: Option<&str>) -> String {
    format!(
      "faction {}, species {}",
      faction.unwrap_or("none"),
      species.unwrap_or("none")
    )
  }
}
