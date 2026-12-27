use std::fmt::Write;

use xrf_fs::GeneratedFile;
use xrf_game_wire::GameDefinitionKindDescription;
use xrf_text::Markdown;

use crate::docs::definition::game_definition_page::GameDefinitionPage;
use crate::docs::definition::game_definition_template::GameDefinitionTemplate;
use crate::docs::game_docs::GameDocs;

/// Guide to the kinds of definition, under `definitions/` in the reference: an index, and a page and a template for
/// each kind.
pub(crate) struct GameDefinitionDocs;

impl GameDefinitionDocs {
  /// Rules common to every definition, placed above the index's list of kinds.
  const INTRODUCTION: &'static str = include_str!("definition_docs_introduction.md");

  /// Returns the files, a template without the header: a copy of one must not read as a page to remove.
  pub(crate) fn list(kinds: &[GameDefinitionKindDescription]) -> Vec<GeneratedFile> {
    let mut index: String = format!(
      "{}\n\n## Kinds\n\n| Kind | What it is | Template |\n| --- | --- | --- |\n",
      Self::INTRODUCTION.trim_end()
    );
    let mut files: Vec<GeneratedFile> = Vec::new();

    for kind in kinds {
      let name: &str = &kind.name;
      let template: String = format!("templates/{name}.ltx");
      let about: &str = kind.parts.first().map_or("", |part| &part.about);

      // Writing to a `String` never fails.
      let _ = writeln!(
        index,
        "| [{name}]({name}.md) | {} | [{template}]({template}) |",
        Markdown::escape_prose_cell(about)
      );

      files.push(GameDocs::create_page(
        &format!("definitions/{name}.md"),
        &GameDefinitionPage::write(kind),
      ));
      files.push(GeneratedFile {
        path: format!("definitions/{template}"),
        text: GameDefinitionTemplate::write(kind),
      });
    }

    files.insert(0, GameDocs::create_page("definitions/index.md", &index));

    files
  }
}
