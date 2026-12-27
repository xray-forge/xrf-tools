use xrf_game_serialization::StateSerialize;

use crate::definition::fact_id::FactId;
use crate::value::fact_value::FactValue;

/// Fact the game has set, a row of `WorldFacts`.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub(crate) struct StoredFact {
  #[state(required)]
  pub(crate) fact: FactId,
  #[state(required)]
  pub(crate) value: FactValue,
}
