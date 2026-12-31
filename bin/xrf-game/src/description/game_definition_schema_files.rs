use std::path::Path;

use xrf_error::XrfResult;
use xrf_game_definition::DefinitionKinds;
use xrf_game_state::GameDefinitions;
use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaSet, LtxSchemaWriter};
use xrf_text::LineEndings;

use crate::description::game_definition_schema_describer::GameDefinitionSchemaDescriber;
use crate::description::game_ltx_schema_part::GameLtxSchemaPart;

/// Schema files of the kinds of definition that this build of the game reads.
pub(crate) struct GameDefinitionSchemaFiles;

impl GameDefinitionSchemaFiles {
  const HEADER: &'static str = "; Written by `xrf-game export-schemas`. Export it again instead of editing it.";

  /// Returns the name and the text of each kind's file, by kind.
  pub(crate) fn list() -> Vec<(String, String)> {
    let kinds: DefinitionKinds = GameDefinitions::list_kinds();
    let mut files: Vec<(String, String)> = kinds
      .list()
      .iter()
      .map(|kind| Self::write(kind.name, &GameDefinitionSchemaDescriber::describe(kind)))
      .chain(kinds.get_schemas().list_kinds().map(|(kind, _)| {
        let mut schemas: LtxSchemaSet = LtxSchemaSet::default();

        for part in GameLtxSchemaPart::list(kinds.get_schemas(), kind) {
          schemas.insert(part.name, part.schema.clone());
        }

        Self::write(kind, &schemas)
      }))
      .collect();

    files.sort();

    files
  }

  /// Returns the name and the text of the file of `kind`, which holds `schemas`.
  fn write(kind: &str, schemas: &LtxSchemaSet) -> (String, String) {
    (
      format!("{kind}{}", LtxSchemaReader::FILE_SUFFIX),
      LineEndings::Crlf.apply(&format!("{}\n\n{}", Self::HEADER, LtxSchemaWriter::write(schemas))),
    )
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
