use crate::import::definition_text::DefinitionText;
use crate::level::level_graph_file::LevelGraphFile;

/// Files of every level of a spawn.
#[derive(Debug)]
pub(crate) struct ImportedLevels {
  /// Definition of each level, by its name.
  pub(crate) texts: Vec<DefinitionText>,
  /// Graph of each level, in the order of the spawn.
  pub(crate) graphs: Vec<LevelGraphFile>,
}
