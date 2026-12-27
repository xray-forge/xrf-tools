use std::io::{self, Write};
use std::path::Path;

use xrf_error::XrfResult;
use xrf_game_config::ConfigSource;
use xrf_game_definition_import::DefinitionImport;
use xrf_game_server::GameFileSystem;

use crate::launch::game_tree_options::GameTreeOptions;
use crate::run::game_exit::GameExit;

/// Import of a tree's definitions from its X-Ray configs, with no game (`import-definitions`).
pub(crate) struct GameRunImportDefinitions;

impl GameRunImportDefinitions {
  /// Writes the definitions of `tree` under `directory`, over existing files when `is_forced`. Standard output lists
  /// the files written and the config values that definitions cannot hold.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing written, when the tree does not mount, its configs do not resolve, a value is one
  /// the game does not take, or a file exists without `is_forced`; and when a file or the output cannot be written.
  pub(crate) fn run(tree: &GameTreeOptions, directory: &Path, is_forced: bool) -> XrfResult<GameExit> {
    let files: GameFileSystem = GameFileSystem::mount(&tree.read_root()?)?;
    let import: DefinitionImport =
      DefinitionImport::read_tree(&files.search()?, files.open_configs()?.get_system().get_ltx())?;

    import.write(directory, is_forced)?;

    Self::write_report(&import, directory, &mut io::stdout().lock())?;

    Ok(GameExit::new(
      GameExit::SUCCESS_CODE,
      format!("{} definition files are written", import.files.len()),
    ))
  }

  /// Writes to `output` each note of `import`, then each file written under `directory`.
  fn write_report(import: &DefinitionImport, directory: &Path, output: &mut impl Write) -> io::Result<()> {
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

    if import.files.is_empty() {
      writeln!(output, "The configs have nothing to import")?;
    }

    Ok(())
  }
}
