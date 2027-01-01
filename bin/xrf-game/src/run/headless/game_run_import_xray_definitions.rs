use std::io::{self, StdoutLock, Write};
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigSource;
use xrf_game_server::{GameConfigs, GameFileSystem};
use xrf_game_xray_definition_import::{DefinitionImportDirectory, XrayDefinitionImport};
use xrf_job::ExecutionRequest;
use xrf_model_xray_import::{ModelImportReport, StagedModelImport};
use xrf_terminal::StandardStream;

use crate::launch::game_import_xray_definitions_plan::GameImportXrayDefinitionsPlan;
use crate::run::game_exit::GameExit;
use crate::run::headless::game_model_import::GameModelImport;

/// Import of a tree's definitions from its X-Ray configs, sounds and spawn, and of its models, with no game
/// (`import-xray-definitions`).
pub(crate) struct GameRunImportXrayDefinitions;

impl GameRunImportXrayDefinitions {
  /// Writes the files of `plan`, with the world of the spawn it names, or of the tree's only one. Standard output lists
  /// the files written, what they cannot hold, and the issues the game finds in the definitions.
  ///
  /// The exit is [`GameExit::INVALID_CONFIGS_CODE`] when the game would refuse the written definitions.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing written, when the tree does not mount, its configs do not resolve, the spawn is
  /// missing or one of several, a value is one the game does not take, or a file exists and is not to be replaced; and
  /// when a file or the output cannot be written.
  pub(crate) fn run(plan: &GameImportXrayDefinitionsPlan) -> XrfResult<GameExit> {
    ExecutionRequest::Auto
      .resolve()
      .build_pool()?
      .install(|| Self::import(plan))
  }

  /// Imports as [`Self::run`] does, on the current pool.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::run`] does.
  fn import(plan: &GameImportXrayDefinitionsPlan) -> XrfResult<GameExit> {
    let directory: &Path = &plan.directory;
    // One for both, since a `..` after a link would lead the models and the definitions to different trees.
    let destination: PathBuf = xrf_fs::resolve_absolute_path(directory)?;
    let definitions: DefinitionImportDirectory<'_> = DefinitionImportDirectory::new(&destination);
    let mut notes: Vec<String> = Vec::new();
    let models: Option<GameModelImport> = GameModelImport::choose(plan.models, &destination, &mut notes)?;
    let files: GameFileSystem = GameFileSystem::mount(&plan.tree.read_root()?)?;
    let spawn: Option<String> = match &plan.spawn {
      Some(name) => Some(name.clone()),
      None => Self::find_spawn(files.list_spawns()?)?,
    };
    let configs: GameConfigs = files.open_configs()?;
    let import: XrayDefinitionImport = XrayDefinitionImport::read_tree(
      configs.get_project(),
      configs.get_system(),
      spawn.as_deref().map(|name| files.read_spawn_file(name)).transpose()?,
    )?;

    // Both are refused before either is written, and the models take the longest.
    definitions.check(&import, plan.is_forced)?;

    let staged: Option<StagedModelImport> = models.as_ref().map(|it| it.stage(&files, plan.is_forced)).transpose()?;
    let removed: Vec<String> = definitions.write(&import, plan.is_forced)?;
    let report: Option<ModelImportReport> = staged.map(StagedModelImport::publish).transpose().map_err(|error| {
      XrfError::invalid(format!(
        "the definitions are written, but not all of the models, which '--force --models' writes again: {error}"
      ))
    })?;

    let mut output: StandardStream<StdoutLock<'_>> = StandardStream::stdout();

    if spawn.is_none() {
      writeln!(
        output,
        "The tree has no spawn, so it gets no level, and no game starts in it"
      )?;
    }

    Self::write_report(&import, directory, &mut output)?;

    if let (Some(models), Some(report)) = (&models, &report) {
      models.write_report(report, &mut output)?;
    }

    for note in notes {
      writeln!(output, "{note}")?;
    }

    for file in removed {
      writeln!(
        output,
        "Removed {}, which this import does not write",
        directory.join(file).display()
      )?;
    }

    for other in definitions.list_other_files(&import)? {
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
