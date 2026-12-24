use crate::source::definition_source::DefinitionSource;

/// The definition files one source gives a game: the base game's, or a mod's. A later layer changes what an earlier one
/// declares only by a patch; the order of the files inside one means nothing.
#[derive(Clone, Debug, Default)]
pub struct DefinitionLayer {
  pub files: Vec<DefinitionSource>,
}
