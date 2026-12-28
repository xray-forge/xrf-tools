use crate::docs::entry::game_docs_entry::GameDocsEntry;

/// Section of a kind's page: the fields of the definition, of a part of it, or those that a word adds to a part.
pub(crate) struct GameDefinitionSection {
  /// Heading and text above the entries, as Markdown; empty for the definition itself.
  pub introduction: String,
  /// Level of the entries' headings.
  pub level: usize,
  pub entries: Vec<GameDocsEntry>,
  /// Whether the fields belong to one word of another field, so that sections of the same part repeat their names.
  pub is_variant: bool,
}
