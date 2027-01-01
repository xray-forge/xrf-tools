use xrf_game_definition::DefinitionKind;

use crate::faction::faction_id::FactionId;
use crate::faction::faction_kind::FactionKind;
use crate::species::species_id::SpeciesId;
use crate::species::species_kind::SpeciesKind;

/// What decides a relation: a pair of factions or of species, the holder's first.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelationPair {
  Factions(FactionId, FactionId),
  /// Two people, one or both of no faction, so nothing is said of them.
  NoFaction,
  Species(SpeciesId, SpeciesId),
}

impl RelationPair {
  /// Returns the kind of definitions whose scale the relation is on.
  pub const fn get_kind(self) -> &'static str {
    match self {
      Self::Factions(..) | Self::NoFaction => FactionKind::NAME,
      Self::Species(..) => SpeciesKind::NAME,
    }
  }
}
