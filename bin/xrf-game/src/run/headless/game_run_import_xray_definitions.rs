use std::io::{self, Write};
use std::path::Path;

use xrf_error::XrfResult;
use xrf_game_config::ConfigSource;
use xrf_game_server::GameFileSystem;
use xrf_game_xray_definition_import::XrayDefinitionImport;

use crate::launch::game_tree_options::GameTreeOptions;
use crate::run::game_exit::GameExit;

/// Import of a tree's definitions from its X-Ray configs, with no game (`import-xray-definitions`).
pub(crate) struct GameRunImportXrayDefinitions;

impl GameRunImportXrayDefinitions {
  /// Writes the definitions of `tree` under `directory`, over existing files when `is_forced`. Standard output lists
  /// the files written, the config values that definitions cannot hold, and the issues the game finds in the files.
  ///
  /// The exit is [`GameExit::INVALID_CONFIGS_CODE`] when the game would refuse the written files.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing written, when the tree does not mount, its configs do not resolve, a value is one
  /// the game does not take, or a file exists without `is_forced`; and when a file or the output cannot be written.
  pub(crate) fn run(tree: &GameTreeOptions, directory: &Path, is_forced: bool) -> XrfResult<GameExit> {
    let files: GameFileSystem = GameFileSystem::mount(&tree.read_root()?)?;
    let import: XrayDefinitionImport =
      XrayDefinitionImport::read_tree(&files.search()?, files.open_configs()?.get_system())?;

    import.write(directory, is_forced)?;

    Self::write_report(&import, directory, &mut io::stdout().lock())?;

    Ok(Self::judge(&import))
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

  /// Writes to `output` each note of `import`, then each file written under `directory` and each issue in them.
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

    for issue in &import.issues {
      writeln!(output, "{issue}")?;
    }

    if import.files.is_empty() {
      writeln!(output, "The configs have nothing to import")?;
    }

    Ok(())
  }
}
