use std::io::{self, StdoutLock, Write};
use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigSource;
use xrf_game_server::{GameConfigs, GameFileSystem};
use xrf_game_xray_definition_import::XrayDefinitionImport;

use crate::launch::game_tree_options::GameTreeOptions;
use crate::run::game_exit::GameExit;

/// Import of a tree's definitions from its X-Ray configs, sounds and spawn, with no game (`import-xray-definitions`).
pub(crate) struct GameRunImportXrayDefinitions;

impl GameRunImportXrayDefinitions {
  /// Writes the definitions of `tree` under `directory`, over existing files when `is_forced`, with the world of its
  /// spawn `spawn`, or of its only one without a name. Standard output lists the files written, what definitions cannot
  /// hold, and the issues the game finds in the files.
  ///
  /// The exit is [`GameExit::INVALID_CONFIGS_CODE`] when the game would refuse the written files.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing written, when the tree does not mount, its configs do not resolve, the spawn is
  /// missing or one of several, a value is one the game does not take, or a file exists without `is_forced`; and when a
  /// file or the output cannot be written.
  pub(crate) fn run(
    tree: &GameTreeOptions,
    directory: &Path,
    spawn: Option<&str>,
    is_forced: bool,
  ) -> XrfResult<GameExit> {
    let files: GameFileSystem = GameFileSystem::mount(&tree.read_root()?)?;
    let spawn: Option<String> = match spawn {
      Some(name) => Some(String::from(name)),
      None => Self::find_spawn(files.list_spawns()?)?,
    };
    let configs: GameConfigs = files.open_configs()?;
    let import: XrayDefinitionImport = XrayDefinitionImport::read_tree(
      configs.get_project(),
      configs.get_system(),
      spawn.as_deref().map(|name| files.read_spawn_file(name)).transpose()?,
    )?;

    let removed: Vec<String> = import.write(directory, is_forced)?;

    let mut output: StdoutLock<'_> = io::stdout().lock();

    if spawn.is_none() {
      writeln!(
        output,
        "The tree has no spawn, so it gets no level, and no game starts in it"
      )?;
    }

    Self::write_report(&import, directory, &mut output)?;

    for file in removed {
      writeln!(
        output,
        "Removed {}, which this import does not write",
        directory.join(file).display()
      )?;
    }

    for other in import.list_other_files(directory)? {
      writeln!(
        output,
        "Left {} as it was, as the import gives no such file",
        directory.join(other).display()
      )?;
    }

    Ok(Self::judge(&import))
  }

  /// Returns the only one of `spawns`; `None` without any.
  ///
  /// # Errors
  ///
  /// Returns an error naming the spawns when there are several.
  pub(crate) fn find_spawn(mut spawns: Vec<String>) -> XrfResult<Option<String>> {
    if spawns.len() > 1 {
      return Err(XrfError::invalid(format!(
        "the tree has several spawns, so '--spawn' must name the one to read the levels from: {}",
        spawns.join(", ")
      )));
    }

    Ok(spawns.pop())
  }

  /// Returns the exit of `import`, whose files are written: success unless the game would refuse them.
  pub(crate) fn judge(import: &XrayDefinitionImport) -> GameExit {
    let written: String = format!("{} definition files are written", import.files.len());

    match import.issues.count_failures() {
      0 => GameExit::new(GameExit::SUCCESS_CODE, written),
      failures => GameExit::new(
        GameExit::INVALID_CONFIGS_CODE,
        format!("{written}, and the game refuses them for {failures} failures"),
      ),
    }
  }

  /// Writes to `output` each note of `import`, then each file and level graph written under `directory` and each issue
  /// in them.
  fn write_report(import: &XrayDefinitionImport, directory: &Path, output: &mut impl Write) -> io::Result<()> {
    for note in &import.notes {
      writeln!(output, "Note, {note}")?;
    }

    for file in &import.files {
      writeln!(
        output,
        "Wrote {} definitions to {}",
        file.definitions,
        directory.join(&file.path).display()
      )?;
    }

    for graph in &import.graphs {
      writeln!(
        output,
        "Wrote a graph of {} vertices to {}",
        graph.vertices,
        directory.join(&graph.path).display()
      )?;
    }

    for issue in &import.issues {
      writeln!(output, "{issue}")?;
    }

    if import.files.is_empty() {
      writeln!(output, "The configs have nothing to import")?;
    }

    Ok(())
  }
}
