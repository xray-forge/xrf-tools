use xrf_text::Markdown;

/// Help text as Markdown prose.
///
/// Help is written for a terminal, so it names files, flags and engine paths plainly; a page shows them as code.
pub(super) struct Prose;

impl Prose {
  /// Characters that can stand before a name.
  const OPENING: &[char] = &['(', '"', '\''];

  /// Characters that can stand after a name.
  const CLOSING: &[char] = &[')', '"', '\'', '.', ',', ';', ':'];

  /// Characters that only a name holds.
  const NAME_MARKS: &[char] = &['/', '\\', '_', '*', '<', '>', '$', '#', '='];

  /// Renders `text` as sentences, the last one ended.
  pub(super) fn render(text: &str) -> String {
    let prose: String = Self::render_names(text.trim());

    if prose.is_empty() || prose.ends_with('.') {
      prose
    } else {
      format!("{prose}.")
    }
  }

  /// Renders the first sentence of `text` for a table cell, without its period.
  pub(super) fn render_summary(text: &str) -> String {
    Markdown::escape_cell(&Self::render_names(Self::split_summary(text).0.trim_end_matches('.')))
  }

  /// Splits `text` after its first sentence.
  pub(super) fn split_summary(text: &str) -> (&str, &str) {
    text
      .match_indices(". ")
      .map(|(index, _)| text.split_at(index + 1))
      .find(|(_, rest)| rest.trim_start().starts_with(char::is_uppercase))
      .map_or((text, ""), |(summary, rest)| (summary, rest.trim_start()))
  }

  /// Marks the names in `text` as code and escapes the rest, leaving code spans as they are.
  fn render_names(text: &str) -> String {
    let segments: Vec<&str> = text.split('`').collect();
    let last: usize = segments.len() - 1;

    segments
      .iter()
      .enumerate()
      .map(|(index, segment)| {
        if index % 2 == 1 && index < last {
          (*segment).to_owned()
        } else {
          segment
            .split(' ')
            .map(Self::render_word)
            .collect::<Vec<String>>()
            .join(" ")
        }
      })
      .collect::<Vec<String>>()
      .join("`")
  }

  fn render_word(word: &str) -> String {
    let name: &str = word.trim_start_matches(Self::OPENING);
    let opening: &str = &word[..word.len() - name.len()];
    let trimmed: &str = name.trim_end_matches(Self::CLOSING);
    // A function's name keeps its brackets.
    let name: &str = if trimmed.ends_with('(') && name[trimmed.len()..].starts_with(')') {
      &name[..=trimmed.len()]
    } else {
      trimmed
    };
    let name: &str = name.strip_suffix("'s").unwrap_or(name);
    let closing: &str = &word[opening.len() + name.len()..];

    // A single quoted word is a value to type.
    if let (Some(opening), Some(closing), false) =
      (opening.strip_suffix('\''), closing.strip_prefix('\''), name.is_empty())
      && !closing.starts_with('s')
    {
      return format!("{opening}`{name}`{closing}");
    }

    if Self::is_name(name) {
      format!("{opening}`{name}`{closing}")
    } else {
      Markdown::escape_prose(word)
    }
  }

  /// Returns whether `word` is a flag, a path, a file name or an extension.
  fn is_name(word: &str) -> bool {
    let is_flag: bool = word
      .trim_start_matches('-')
      .starts_with(|first: char| first.is_ascii_alphabetic())
      && word.starts_with('-');
    let has_extension: bool = word
      .split('.')
      .skip(1)
      .any(|part| part.starts_with(|first: char| first.is_ascii_alphabetic()));

    is_flag || has_extension || word.contains(Self::NAME_MARKS)
  }
}

#[cfg(test)]
mod tests {
  use super::Prose;

  #[test]
  fn marks_names_as_code_and_ends_the_sentence() {
    for (text, expected) in [
      (
        "Reads level.geom, or <name>.db0 (with --force)",
        "Reads `level.geom`, or `<name>.db0` (with `--force`).",
      ),
      (
        "The scene's .level. Its parts are in build.prj's directory.",
        "The scene's `.level`. Its parts are in `build.prj`'s directory.",
      ),
      (
        "'auto', a count, or a share such as '50%'",
        "`auto`, a count, or a share such as `50%`.",
      ),
      ("As profile_name() returns it", "As `profile_name()` returns it."),
      ("A game on X-Ray from 0.25 to -90", "A game on X-Ray from 0.25 to -90."),
      ("Writes `part#<n>.ogf` as it is", "Writes `part#<n>.ogf` as it is."),
      ("", ""),
    ] {
      assert_eq!(Prose::render(text), expected);
    }
  }

  #[test]
  fn splits_the_first_sentence_from_the_rest() {
    assert_eq!(
      Prose::split_summary("Build a scene. It writes level.game. Then more"),
      ("Build a scene.", "It writes level.game. Then more")
    );
    assert_eq!(Prose::split_summary("Print a *.spawn"), ("Print a *.spawn", ""));
    assert_eq!(
      Prose::render_summary("Pack a|b into *.db. It is fast"),
      "Pack a\\|b into `*.db`"
    );
  }
}
