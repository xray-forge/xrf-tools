use std::fmt::Write;

use xrf_fs::GeneratedFile;
use xrf_game_wire::GameDefinitionKindDescription;

use crate::docs::definition::game_definition_page::GameDefinitionPage;
use crate::docs::game_docs::GameDocs;
use crate::docs::game_docs_text::GameDocsText;

/// Guide to the kinds of definition, under `definitions/` in the reference: an index, and a page for each kind.
pub(crate) struct GameDefinitionDocs;

impl GameDefinitionDocs {
  /// Rules common to every definition, placed above the index's list of kinds.
  const INTRODUCTION: &'static str = include_str!("definition_docs_introduction.md");

  pub(crate) fn list(kinds: &[GameDefinitionKindDescription]) -> Vec<GeneratedFile> {
    let mut index: String = format!(
      "{}\n\n## Kinds\n\n| Kind | Purpose |\n| --- | --- |\n",
      Self::INTRODUCTION.trim_end()
    );

    for kind in kinds {
      let about: &str = kind.parts.first().map_or("", |part| &part.about);

      // Writing to a `String` never fails.
      let _ = writeln!(
        index,
        "| {} | {} |",
        GameDocsText::format_link(&kind.name, &format!("./{}.md", kind.name)),
        GameDocsText::format_summary_cell(about)
      );
    }

    let mut files: Vec<GeneratedFile> = vec![GameDocs::create_page("definitions/index.md", &index)];

    files.extend(kinds.iter().map(|kind| {
      GameDocs::create_page(
        &format!("definitions/{}.md", kind.name),
        &GameDefinitionPage::write(kind),
      )
    }));

    files
  }
}
