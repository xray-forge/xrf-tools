use xrf_game_wire::GameAvailability;
use xrf_text::Markdown;

/// Text shared by the pages of the reference.
pub(crate) struct GameDocsText;

impl GameDocsText {
  /// Note of what a release run refuses.
  pub(crate) const DEVELOPMENT: &'static str = "Development runs only.";

  /// Formats `help` as sentences: a capital first, a full stop last. Help lines are written without either.
  pub(crate) fn format_sentence(help: &str) -> String {
    let help: &str = help.trim();
    let mut letters = help.chars();
    let mut text: String = letters
      .next()
      .map(|first| first.to_uppercase().chain(letters).collect())
      .unwrap_or_default();

    if !text.is_empty() && !text.ends_with(['.', '!', '?', ':']) {
      text.push('.');
    }

    text
  }

  /// Formats `help` as a paragraph, with a note when only development runs have what it describes.
  pub(crate) fn format_about(help: &str, availability: GameAvailability) -> String {
    let mut text: String = Markdown::escape_prose(&Self::format_sentence(help));

    if availability == GameAvailability::Development {
      text.push_str("\n\n");
      text.push_str(Self::DEVELOPMENT);
    }

    text
  }

  /// Formats `help` as a table cell of one line, followed by `notes`, each a sentence.
  pub(crate) fn format_cell(help: &str, notes: &[String]) -> String {
    let help: String = Self::format_sentence(help);
    let words: Vec<&str> = help
      .split_whitespace()
      .chain(notes.iter().map(String::as_str))
      .collect();

    Markdown::escape_prose_cell(&words.join(" "))
  }

  /// Formats `words` as inline code, with commas between them.
  pub(crate) fn format_words<'a>(words: impl IntoIterator<Item = &'a str>) -> String {
    words
      .into_iter()
      .map(|word| format!("`{word}`"))
      .collect::<Vec<String>>()
      .join(", ")
  }

  /// Formats a link to the section of this page headed by the code `name`, such as `camera pose`.
  pub(crate) fn format_section_link(name: &str) -> String {
    format!("[`{name}`](#{})", name.replace(' ', "-"))
  }

  /// Returns the cell for whether something `is_required`.
  pub(crate) fn format_required(is_required: bool) -> &'static str {
    if is_required { "yes" } else { "" }
  }
}
