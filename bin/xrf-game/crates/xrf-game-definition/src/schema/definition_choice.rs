use crate::read::definition_value::DefinitionValue;

/// Value that is one of a few words, implemented by the derive of the same name.
pub trait DefinitionChoice: DefinitionValue {
  /// Returns the word that definitions write it as.
  fn get_name(&self) -> &'static str;
}
