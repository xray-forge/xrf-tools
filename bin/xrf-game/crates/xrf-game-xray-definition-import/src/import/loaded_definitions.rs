use xrf_definition::{DefinitionIssues, DefinitionLayer};
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigFile;
use xrf_game_definition::DefinitionLoader;
use xrf_game_graph::LevelGraph;
use xrf_game_state::{GameDefinitions, LevelContents};
use xrf_sound_definition::SoundDefinitions;

use crate::import::definition_import_file::DefinitionImportFile;
use crate::level::level_graph_file::LevelGraphFile;
use crate::level::level_import::LevelImport;
use crate::sound::sound_import::SoundImport;

/// Imported files as the game loads them, with every issue it finds.
///
/// The writer checks each value by its field alone. This also finds what only the system reading a kind refuses.
#[derive(Debug)]
pub(crate) struct LoadedDefinitions {
  pub(crate) definitions: GameDefinitions,
  pub(crate) issues: DefinitionIssues,
}

impl LoadedDefinitions {
  /// Loads `files` as the game does, those for sounds and those of each level apart, for the sections of `system`.
  pub(crate) fn load(files: &[DefinitionImportFile], system: &ConfigFile) -> Self {
    let create_layer = |is_read: &dyn Fn(&str) -> bool| DefinitionLayer {
      files: files
        .iter()
        .filter(|file| is_read(&file.path))
        .map(DefinitionImportFile::to_source)
        .collect(),
    };
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let sounds: SoundDefinitions = SoundDefinitions::read(&[create_layer(&SoundImport::has_file)], &mut issues);
    let create_loader = |level: Option<&str>| {
      let layer: DefinitionLayer =
        create_layer(&|path| !SoundImport::has_file(path) && LevelImport::find_level(path) == level);

      DefinitionLoader::new(GameDefinitions::list_kinds(), &[layer])
    };
    let mut loader: DefinitionLoader = create_loader(None).with_others(sounds.get_names().clone());
    let definitions: GameDefinitions = GameDefinitions::read(&mut loader, Some(system));

    issues.append(loader.finish());

    for level in definitions.levels.list_names() {
      let mut loader: DefinitionLoader = create_loader(Some(level)).with_others(definitions.get_names().clone());

      LevelContents::read(&mut loader, level, &definitions);
      issues.append(loader.finish());
    }

    Self { definitions, issues }
  }

  /// Joins `graphs` into the world's graph as a start does, by the levels of the definitions.
  ///
  /// # Errors
  ///
  /// Returns the error that a start would stop at, as for a vertex or an edge that is no number.
  pub(crate) fn check_graph(&self, graphs: &[LevelGraphFile]) -> XrfResult {
    self
      .definitions
      .levels
      .create_graph(|name| {
        let path: String = LevelGraphFile::get_path(name);
        let file: &LevelGraphFile = graphs
          .iter()
          .find(|graph| graph.path == path)
          .ok_or_else(|| XrfError::invalid(format!("the level '{name}' has no graph")))?;

        LevelGraph::decode(&file.bytes)
      })
      .map(drop)
      .map_err(|error| XrfError::invalid(format!("the game would refuse the spawn's graph: {error}")))
  }
}
