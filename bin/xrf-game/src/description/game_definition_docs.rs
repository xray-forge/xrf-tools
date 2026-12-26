use std::io::Write;
use std::path::Path;

use xrf_error::XrfResult;
use xrf_fs::StagedFile;
use xrf_game_definition::{DefinitionDocument, DefinitionDocumentation};
use xrf_game_state::GameDefinitions;

/// Writer of the reference pages and templates for every kind of definition the game reads (`export-definition-docs`).
pub struct GameDefinitionDocs;

impl GameDefinitionDocs {
  /// Rules common to every definition, placed above the index's list of kinds.
  const INTRODUCTION: &'static str = include_str!("definition_docs_introduction.md");

  /// Writes every file under `directory`, replacing those of the same names, then reports it on `output`.
  ///
  /// # Errors
  ///
  /// Returns an error for a file or an `output` that cannot be written.
  pub fn write(directory: &Path, output: &mut impl Write) -> XrfResult<()> {
    let documents: Vec<DefinitionDocument> =
      DefinitionDocumentation::write(Self::INTRODUCTION, &GameDefinitions::list_kinds());

    for document in &documents {
      StagedFile::write_creating_directories(&directory.join(&document.path), document.text.as_bytes())?;
    }

    writeln!(output, "Wrote {} files to {}", documents.len(), directory.display())?;

    Ok(())
  }
}
