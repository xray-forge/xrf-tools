use crate::schema::definition_variant::DefinitionVariant;

/// Fields that a part has beside its own, picked by the word of one of them, as an action has its parameters. Each is
/// a value or a list of values.
#[derive(Clone, Debug)]
pub struct DefinitionVariants {
  /// Name of the field whose word picks the variant.
  pub field: &'static str,
  pub variants: Vec<DefinitionVariant>,
  /// Whether the part is written as a call of the word, such as `give_item(actor, medkit)`.
  pub is_call: bool,
}

impl DefinitionVariants {
  /// Returns the variant that `word` picks.
  pub(crate) fn find(&self, word: &str) -> Option<&DefinitionVariant> {
    self.variants.iter().find(|variant| variant.name == word)
  }
}
