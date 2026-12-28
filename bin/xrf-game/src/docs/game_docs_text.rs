use xrf_game_wire::{GameAvailability, GameWordDescription};
use xrf_text::Markdown;

/// Text shared by the pages of the reference.
pub(crate) struct GameDocsText;

impl GameDocsText {
  /// Note of what a release run refuses.
  const DEVELOPMENT: &'static str = "Development runs only.";

  /// Formats each paragraph of `help` as sentences: a capital first, a full stop last. Help is written without either.
  pub(crate) fn format_sentence(help: &str) -> String {
    help
      .split("\n\n")
      .map(Self::format_paragraph)
      .collect::<Vec<String>>()
      .join("\n\n")
  }

  fn format_paragraph(text: &str) -> String {
    let mut letters = text.trim().chars();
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

  /// Formats the first paragraph of `help` as a table cell.
  pub(crate) fn format_summary_cell(help: &str) -> String {
    let summary: &str = help.split("\n\n").next().unwrap_or_default();

    Markdown::escape_prose_cell(&Self::format_paragraph(summary))
  }

  /// Formats `words` as inline code, with commas between them.
  pub(crate) fn format_words<'a>(words: impl IntoIterator<Item = &'a str>) -> String {
    words
      .into_iter()
      .map(|word| format!("`{word}`"))
      .collect::<Vec<String>>()
      .join(", ")
  }

  /// Joins `words` as inline code, as in a sentence.
  pub(crate) fn join_words<'a>(words: impl IntoIterator<Item = &'a str>) -> String {
    let words: Vec<String> = words.into_iter().map(|word| format!("`{word}`")).collect();

    match words.split_last() {
      Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
      _ => words.concat(),
    }
  }

  /// Lists the meanings of `words`, those of one meaning together. Returns nothing without words.
  pub(crate) fn list_words(words: &[GameWordDescription]) -> String {
    if words.is_empty() {
      return String::new();
    }

    let mut text: String = String::from("\nValues:\n\n");

    for (index, word) in words.iter().enumerate() {
      if words[..index].iter().any(|earlier| earlier.about == word.about) {
        continue;
      }

      let names: String = Self::format_words(
        words[index..]
          .iter()
          .filter(|other| other.about == word.about)
          .map(|other| other.name.as_str()),
      );

      text.push_str(&format!(
        "- {names}: {}\n",
        Markdown::escape_prose(&Self::format_sentence(&word.about))
      ));
    }

    text
  }

  /// Formats a link to `target` that shows `name` as code.
  pub(crate) fn format_link(name: &str, target: &str) -> String {
    format!("[`{}`]({target})", Markdown::escape_cell(name))
  }
}
