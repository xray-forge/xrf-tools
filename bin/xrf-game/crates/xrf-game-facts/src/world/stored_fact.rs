use xrf_game_archive::Archived;

use crate::definition::fact_id::FactId;
use crate::value::fact_value::FactValue;

/// Fact the game has set, a row of `WorldFacts`.
#[derive(Clone, Debug, Eq, PartialEq, Archived)]
pub(crate) struct StoredFact {
  #[archived(required)]
  pub(crate) fact: FactId,
  #[archived(required)]
  pub(crate) value: FactValue,
}
