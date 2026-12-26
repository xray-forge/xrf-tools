/// Source of an attribute's base value. The creature's row keeps only values that nothing else keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttributeBase {
  /// Value kept in the creature's row, starting at `default`, such as satiety, radiation and alcohol.
  Stored { default: f32 },
  /// Value from the config of the system that reads it, such as a rate or an immunity. The row holds only its
  /// modifiers.
  Configured,
  /// Value kept by another system: health, stamina and wounds. Effects change it only through instant changes
  /// (`CreatureAttributeChange`).
  Owned,
}
