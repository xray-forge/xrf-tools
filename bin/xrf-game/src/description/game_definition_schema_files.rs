use std::path::Path;

use xrf_error::XrfResult;
use xrf_game_state::GameDefinitions;
use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaWriter};
use xrf_text::LineEndings;

use crate::description::game_definition_schema_describer::GameDefinitionSchemaDescriber;

/// Schema files of the kinds of definition that this build of the game reads.
pub(crate) struct GameDefinitionSchemaFiles;

impl GameDefinitionSchemaFiles {
  const HEADER: &'static str = "; Written by `xrf-game export-schemas`. Export it again instead of editing it.";

  /// Returns the name and the text of each kind's file, by kind.
  pub(crate) fn list() -> Vec<(String, String)> {
    GameDefinitions::list_kinds()
      .list()
      .iter()
      .map(|kind| {
        let schemas: String = LtxSchemaWriter::write(&GameDefinitionSchemaDescriber::describe(kind));

        (
          format!("{}{}", kind.name, LtxSchemaReader::FILE_SUFFIX),
          LineEndings::Crlf.apply(&format!("{}\n\n{schemas}", Self::HEADER)),
        )
      })
      .collect()
  }

  /// Writes every file under `directory`, which is created if need be, and returns their count.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be created or a file cannot be written.
  pub(crate) fn export(directory: &Path) -> XrfResult<usize> {
    let files: Vec<(String, String)> = Self::list();

    xrf_fs::create_dir_all(directory)?;

    for (name, text) in &files {
      xrf_fs::write(directory.join(name), text)?;
    }

    Ok(files.len())
  }
}
