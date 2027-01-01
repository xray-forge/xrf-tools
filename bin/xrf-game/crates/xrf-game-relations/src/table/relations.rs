use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Persistent, Store};

use crate::faction::faction_id::FactionId;
use crate::species::creature_species::CreatureSpecies;
use crate::table::relation::Relation;
use crate::table::relation_definitions::RelationDefinitions;
use crate::table::relation_pair::RelationPair;

/// Read access to how the objects of a running game regard each other.
#[derive(Clone, Copy, Debug)]
pub struct Relations<'a> {
  pub definitions: &'a RelationDefinitions,
  /// Species of creatures, by entity.
  pub species: &'a CreatureSpecies,
  /// Faction of each person and squad.
  pub factions: &'a Store<FactionId, Persistent>,
  pub objects: &'a ObjectRegistry,
}

impl<'a> Relations<'a> {
  /// Returns how `holder` regards `target`, or `None` where nothing tells: one of them has neither a faction nor a
  /// species, or they have one each.
  pub fn find(&self, holder: ObjectId, target: ObjectId) -> Option<Relation<'a>> {
    self.definitions.get(self.find_pair(holder, target)?)
  }

  /// Returns the name of the faction of object `id`, or `None` when it has none.
  pub fn get_faction_name(&self, id: ObjectId) -> Option<&'a str> {
    self.definitions.factions.get_name(*self.factions.get(id)?)
  }

  /// Returns the name of the species of object `id`, or `None` when it has none.
  pub fn get_species_name(&self, id: ObjectId) -> Option<&'a str> {
    self.definitions.species.get_name(self.species.find(self.objects, id)?)
  }

  /// Returns what decides how `holder` regards `target`.
  ///
  /// It is their factions where both have one, as two people and squads do, and otherwise their species, as X-Ray's
  /// stalkers and monsters judge (`CAI_Stalker::tfGetRelationType`).
  pub fn find_pair(&self, holder: ObjectId, target: ObjectId) -> Option<RelationPair> {
    if let (Some(holder), Some(target)) = (self.factions.get(holder), self.factions.get(target)) {
      return Some(RelationPair::Factions(*holder, *target));
    }

    Some(RelationPair::Species(
      self.species.find(self.objects, holder)?,
      self.species.find(self.objects, target)?,
    ))
  }
}
