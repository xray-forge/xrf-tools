/// Where an attribute's base value comes from, so a creature's row keeps only what nothing else keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttributeBase {
  /// The creature's row keeps the value, starting at `default`: satiety, radiation, alcohol.
  Stored { default: f32 },
  /// The system reading it gives the base from its own config (a rate, an immunity), so the row holds only the
  /// modifiers on it.
  Configured,
  /// Another system keeps the value (health, stamina, wounds); effects change it only by instant changes
  /// (`CreatureAttributeChange`) that system takes.
  Owned,
}
