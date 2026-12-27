use xrf_game_expression::{ExpressionValue, ExpressionValues};

use crate::definition::fact_definitions::FactDefinitions;
use crate::definition::fact_id::FactId;
use crate::value::fact_value::FactValue;
use crate::world::world_facts::WorldFacts;

/// Current values of a game's facts: the value the game set, or the default.
#[derive(Clone, Copy, Debug)]
pub struct FactValues<'a> {
  definitions: &'a FactDefinitions,
  facts: &'a WorldFacts,
}

impl<'a> FactValues<'a> {
  /// Creates the values of `facts` by `definitions`.
  pub fn new(definitions: &'a FactDefinitions, facts: &'a WorldFacts) -> Self {
    Self { definitions, facts }
  }

  /// Returns the value of `fact`, or `None` for an id of other definitions.
  pub fn get(&self, fact: FactId) -> Option<&'a FactValue> {
    self
      .facts
      .get_stored(fact)
      .or_else(|| self.definitions.get(fact).map(|declared| &declared.default))
  }
}

impl ExpressionValues for FactValues<'_> {
  fn get(&self, fact: u32) -> Option<ExpressionValue<'_>> {
    match FactValues::get(self, self.definitions.find_id(fact)?)? {
      FactValue::Boolean(value) => Some(ExpressionValue::Boolean(*value)),
      FactValue::Integer(value) => Some(ExpressionValue::Integer(*value)),
      FactValue::Definition(name) => name.as_deref().map(ExpressionValue::Definition),
      FactValue::Entity(entity) => entity.map(ExpressionValue::Entity),
    }
  }
}
