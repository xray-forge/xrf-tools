use xrf_game_definition::DefinitionKind;

use crate::faction::faction_id::FactionId;
use crate::faction::faction_kind::FactionKind;
use crate::species::species_id::SpeciesId;
use crate::species::species_kind::SpeciesKind;

/// Pair of factions or of species that decides a relation, the holder's first.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelationPair {
  Factions(FactionId, FactionId),
  Species(SpeciesId, SpeciesId),
}

impl RelationPair {
  /// Returns the kind of definitions that the pair is of.
  pub const fn get_kind(self) -> &'static str {
    match self {
      Self::Factions(..) => FactionKind::NAME,
      Self::Species(..) => SpeciesKind::NAME,
    }
  }
}
