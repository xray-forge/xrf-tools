use xrf_fs::GeneratedFile;
use xrf_game_definition::{DefinitionDocument, DefinitionDocumentation};
use xrf_game_state::GameDefinitions;

use crate::docs::game_docs::GameDocs;

/// Pages and templates for every kind of definition the game reads, under `definitions/` in the reference.
pub(crate) struct GameDefinitionDocs;

impl GameDefinitionDocs {
  /// Rules common to every definition, placed above the index's list of kinds.
  const INTRODUCTION: &'static str = include_str!("definition_docs_introduction.md");

  /// Returns the files, a template without the header: a copy of one must not read as a page to remove.
  pub(crate) fn list() -> Vec<GeneratedFile> {
    DefinitionDocumentation::write(Self::INTRODUCTION, &GameDefinitions::list_kinds())
      .into_iter()
      .map(|DefinitionDocument { path, text }| {
        let is_template: bool = path.starts_with("templates/");
        let path: String = format!("definitions/{path}");

        if is_template {
          GeneratedFile { path, text }
        } else {
          GameDocs::create_page(&path, &text)
        }
      })
      .collect()
  }
}
