use crate::source::definition_source::DefinitionSource;

/// Definition files of one source: the base game or a mod.
///
/// A layer changes an earlier layer's definitions only by patches. The order of its files does not matter.
#[derive(Clone, Debug, Default)]
pub struct DefinitionLayer {
  pub files: Vec<DefinitionSource>,
}
