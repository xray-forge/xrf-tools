use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::species::species_id::SpeciesId;
use crate::table::relation_table::RelationTable;

/// Species of every creature that has one, by entity, read once at a game's start.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct CreatureSpecies {
  /// Names, as the definitions give them.
  names: BTreeMap<EntityName, String>,
  #[serde(skip)]
  ids: BTreeMap<EntityName, SpeciesId>,
}

impl CreatureSpecies {
  /// Creates a table of the species that `names` gives each entity. One that `species` does not declare is left out.
  pub fn new(species: &RelationTable<SpeciesId>, names: impl IntoIterator<Item = (EntityName, String)>) -> Self {
    let mut table: Self = Self::default();

    for (entity, name) in names {
      if let Some(id) = species.find(&name) {
        table.ids.insert(entity.clone(), id);
        table.names.insert(entity, name);
      }
    }

    table
  }

  /// Returns the species of object `id`, or `None` for one that does not exist or has none.
  pub fn find(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<SpeciesId> {
    self.ids.get(objects.get_entity(id)?).copied()
  }

  pub fn len(&self) -> usize {
    self.ids.len()
  }

  pub fn is_empty(&self) -> bool {
    self.ids.is_empty()
  }
}
