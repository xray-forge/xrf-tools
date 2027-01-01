use serde::Serialize;
use xrf_game_definition::{Definition, DefinitionReferenceMap};

use crate::species::species_kind::SpeciesKind;
use crate::table::relation_rules::RelationRules;

/// A species of creatures, and how it regards the others. X-Ray's monster community.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = SpeciesKind)]
pub struct SpeciesDefinition {
  /// Regard for each species that `regards` leaves out, but for itself.
  pub others: Option<f32>,
  /// Regard for this species by each other one that says nothing of it.
  pub from_others: Option<f32>,
  /// Regard for each species named, this one among them: the higher the number, the friendlier.
  pub regards: DefinitionReferenceMap<SpeciesKind, f32>,
}

impl From<SpeciesDefinition> for RelationRules {
  fn from(definition: SpeciesDefinition) -> Self {
    let SpeciesDefinition {
      others,
      from_others,
      regards,
    } = definition;

    Self {
      derives_from: None,
      others,
      from_others,
      regards: Self::collect_regards(&regards),
    }
  }
}
