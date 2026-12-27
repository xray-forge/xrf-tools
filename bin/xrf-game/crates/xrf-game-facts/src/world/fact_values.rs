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

  /// Returns whether the boolean fact `name` is true. A fact that is not declared, or of another type, is not.
  pub fn is_true(&self, name: &str) -> bool {
    self
      .definitions
      .find(name)
      .and_then(|fact| self.get(fact))
      .is_some_and(|value| *value == FactValue::Boolean(true))
  }
}
