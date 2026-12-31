use xrf_definition::DefinitionSource;

/// Definition file of models, as it was read.
pub(crate) struct ModelDefinitionFile {
  pub(crate) source: DefinitionSource,
  /// Whether it is where the game looks.
  pub(crate) is_in_place: bool,
}
