use serde::Serialize;

use crate::species::species_id::SpeciesId;

/// Species of an entity, written by its name alone.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct NamedSpecies {
  pub(crate) name: String,
  #[serde(skip)]
  pub(crate) id: SpeciesId,
}
