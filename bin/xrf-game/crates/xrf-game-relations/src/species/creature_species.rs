use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::species::named_species::NamedSpecies;
use crate::species::species_id::SpeciesId;
use crate::table::relation_table::RelationTable;

/// Species of every creature that has one, by entity, read once at a game's start.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct CreatureSpecies {
  species: BTreeMap<EntityName, NamedSpecies>,
}

impl CreatureSpecies {
  /// Creates a table of the species that `names` gives each entity. One that `species` does not declare is left out.
  pub fn new(species: &RelationTable<SpeciesId>, names: impl IntoIterator<Item = (EntityName, String)>) -> Self {
    Self {
      species: names
        .into_iter()
        .filter_map(|(entity, name)| {
          let id: SpeciesId = species.find(&name)?;

          Some((entity, NamedSpecies { name, id }))
        })
        .collect(),
    }
  }

  /// Returns the species of object `id`, or `None` for one that does not exist or has none.
  pub fn find(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<SpeciesId> {
    self.species.get(objects.get_entity(id)?).map(|species| species.id)
  }

  pub fn len(&self) -> usize {
    self.species.len()
  }

  pub fn is_empty(&self) -> bool {
    self.species.is_empty()
  }
}
