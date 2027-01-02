use crate::tests::words::worded_file::WordedFile;

/// Words refused anywhere in a file, inside longer ones and identifiers too.
pub(super) struct RefusedWords {
  /// Lowercase.
  pub(super) words: &'static [&'static str],
  /// Lowercase phrases that hold a refused word and mean something else.
  pub(super) allowed: &'static [&'static str],
}

impl RefusedWords {
  /// Lists every line that holds a refused word, and every path that does.
  pub(super) fn list_problems(&self, files: &[WordedFile]) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();

    for WordedFile { path, text } in files {
      problems.extend(self.find(path).map(|word| format!("{path} is named by \"{word}\".")));
      problems.extend(
        text
          .lines()
          .enumerate()
          .filter_map(|(index, line)| Some(format!("{path}:{} says \"{}\".", index + 1, self.find(line)?))),
      );
    }

    problems
  }

  fn find(&self, text: &str) -> Option<&'static str> {
    let text: String = self
      .allowed
      .iter()
      .fold(text.to_lowercase(), |text, phrase| text.replace(phrase, ""));

    self.words.iter().find(|word| text.contains(**word)).copied()
  }
}
