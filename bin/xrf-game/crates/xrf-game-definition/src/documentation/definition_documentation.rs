use std::fmt::Write;

use xrf_text::Markdown;

use crate::documentation::definition_document::DefinitionDocument;
use crate::documentation::definition_page::DefinitionPage;
use crate::documentation::definition_template::DefinitionTemplate;
use crate::schema::definition_kind_schema::DefinitionKindSchema;

/// Writes a guide to a game's definitions: an index, and a page and a template for each kind.
pub struct DefinitionDocumentation;

impl DefinitionDocumentation {
  /// Writes every file, the index first: `introduction`, then a list of `kinds`.
  pub fn write(introduction: &str, kinds: &[DefinitionKindSchema]) -> Vec<DefinitionDocument> {
    let mut index: String = format!(
      "{}\n\n## Kinds\n\n| Kind | What it is | Template |\n| --- | --- | --- |\n",
      introduction.trim_end()
    );
    let mut documents: Vec<DefinitionDocument> = Vec::new();

    for kind in kinds {
      let page: String = format!("{}.md", kind.name);
      let template: String = format!("templates/{}.ltx", kind.name);

      // Writing to a `String` never fails.
      let _ = writeln!(
        index,
        "| [{}]({page}) | {} | [{template}]({template}) |",
        kind.name,
        Markdown::escape_prose_cell(kind.schema.help)
      );

      documents.push(DefinitionDocument {
        path: page,
        text: DefinitionPage::write(kind),
      });
      documents.push(DefinitionDocument {
        path: template,
        text: DefinitionTemplate::write(kind),
      });
    }

    documents.insert(
      0,
      DefinitionDocument {
        path: String::from("index.md"),
        text: index,
      },
    );

    documents
  }
}
