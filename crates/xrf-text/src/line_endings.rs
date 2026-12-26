use std::str::FromStr;

use xrf_error::{XrfError, XrfResult};

/// Line ending of generated and rewritten text files.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineEndings {
  Lf,
  Crlf,
}

impl LineEndings {
  /// Returns the characters of this ending.
  #[inline]
  pub fn as_str(self) -> &'static str {
    match self {
      Self::Lf => "\n",
      Self::Crlf => "\r\n",
    }
  }

  /// Returns the more frequent of LF and CRLF, LF on a tie, or `None` with neither.
  pub fn detect(content: &[u8]) -> Option<Self> {
    let mut lf: usize = 0;
    let mut crlf: usize = 0;

    for (index, byte) in content.iter().enumerate() {
      if *byte != b'\n' {
        continue;
      }

      if index > 0 && content[index - 1] == b'\r' {
        crlf += 1;
      } else {
        lf += 1;
      }
    }

    if lf == 0 && crlf == 0 {
      return None;
    }

    Some(if crlf > lf { Self::Crlf } else { Self::Lf })
  }

  /// Converts CRLF and bare CR to LF, for comparing texts whatever their line endings.
  pub fn normalize(content: &str) -> String {
    Self::Lf.apply(content)
  }

  /// Rewrites every line ending in `content` (CRLF, bare CR or LF) as this one, in one pass.
  ///
  /// Each search is for one character, which runs as a `memchr` scan; a search for either of two is several times
  /// slower.
  pub fn apply(self, content: &str) -> String {
    match self {
      Self::Lf => Self::rewrite_as_lf(content),
      Self::Crlf => Self::rewrite_as_crlf(content),
    }
  }

  /// Replaces each CR, with the LF after it if there is one, by an LF.
  fn rewrite_as_lf(content: &str) -> String {
    let bytes: &[u8] = content.as_bytes();
    let mut rewritten: String = String::with_capacity(content.len());
    let mut start: usize = 0;

    for (index, _) in content.match_indices('\r') {
      rewritten.push_str(&content[start..index]);
      rewritten.push('\n');
      start = index + 1 + usize::from(bytes.get(index + 1) == Some(&b'\n'));
    }

    rewritten.push_str(&content[start..]);
    rewritten
  }

  /// Splits on LF: a CR closing a line belongs to its CRLF, and any other CR is a bare break.
  fn rewrite_as_crlf(content: &str) -> String {
    // LF text gains a CR per line, and an extra 1/32 of the size covers a config without a second reallocation.
    let mut rewritten: String = String::with_capacity(content.len() + content.len() / 32);
    let mut lines = content.split('\n').peekable();

    while let Some(line) = lines.next() {
      let is_last: bool = lines.peek().is_none();
      // Only a line closed by LF can end in a CRLF's CR; a CR closing the text is a bare break.
      let body: &str = if is_last {
        line
      } else {
        line.strip_suffix('\r').unwrap_or(line)
      };

      for (index, piece) in body.split('\r').enumerate() {
        if index > 0 {
          rewritten.push_str("\r\n");
        }

        rewritten.push_str(piece);
      }

      if !is_last {
        rewritten.push_str("\r\n");
      }
    }

    rewritten
  }
}

impl FromStr for LineEndings {
  type Err = XrfError;

  /// Parses the case-sensitive names `lf` and `crlf`.
  ///
  /// # Errors
  ///
  /// Returns an error for any other spelling, uppercase names and `cr` included.
  fn from_str(value: &str) -> XrfResult<Self> {
    match value {
      "lf" => Ok(Self::Lf),
      "crlf" => Ok(Self::Crlf),
      _ => Err(XrfError::invalid(format!(
        "Unsupported line endings '{value}'. Expected lf or crlf."
      ))),
    }
  }
}

#[cfg(test)]
mod tests {
  use std::str::FromStr;

  use super::LineEndings;

  #[test]
  fn parses_the_two_spellings_and_refuses_everything_else() {
    assert_eq!(LineEndings::from_str("lf").unwrap(), LineEndings::Lf);
    assert_eq!(LineEndings::from_str("crlf").unwrap(), LineEndings::Crlf);
    assert!(LineEndings::from_str("LF").is_err());
    assert!(LineEndings::from_str("cr").is_err());
  }

  #[test]
  fn normalizes_every_spelling_to_lf() {
    assert_eq!(LineEndings::normalize("a\r\nb\rc\nd"), "a\nb\nc\nd");
  }

  #[test]
  fn applies_endings_over_whatever_was_there() {
    assert_eq!(LineEndings::Lf.apply("a\r\nb\nc"), "a\nb\nc");
    assert_eq!(LineEndings::Crlf.apply("a\r\nb\nc"), "a\r\nb\r\nc");
  }

  /// Every mix of CR and LF: CRLF is one break, a bare CR or LF one each.
  #[test]
  fn rewrites_every_mix_of_breaks_as_the_replace_chain_did() {
    let cases: [&str; 12] = [
      "",
      "a",
      "\r",
      "\n",
      "\r\n",
      "\n\r",
      "\r\r\n",
      "\r\n\n",
      "\r\n\r\n",
      "a\rb\r\nc\nd\r",
      "\n\r\n\r",
      "ы\r\nы\rы\n",
    ];

    for case in cases {
      let normalized: String = case.replace("\r\n", "\n").replace('\r', "\n");

      assert_eq!(LineEndings::normalize(case), normalized, "{case:?}");
      assert_eq!(LineEndings::Lf.apply(case), normalized, "{case:?}");
      assert_eq!(
        LineEndings::Crlf.apply(case),
        normalized.replace('\n', "\r\n"),
        "{case:?}"
      );
    }
  }

  #[test]
  fn detects_the_dominant_ending() {
    assert_eq!(LineEndings::detect(b"a\nb\nc"), Some(LineEndings::Lf));
    assert_eq!(LineEndings::detect(b"a\r\nb\r\nc"), Some(LineEndings::Crlf));
    assert_eq!(LineEndings::detect(b"a\r\nb\r\nc\nd"), Some(LineEndings::Crlf));
    assert_eq!(LineEndings::detect(b"a\r\nb\nc\nd"), Some(LineEndings::Lf));
  }

  #[test]
  fn a_file_with_nothing_to_preserve_answers_nothing() {
    assert_eq!(LineEndings::detect(b""), None);
    assert_eq!(LineEndings::detect(b"{}"), None);
    // A bare CR is not a line ending to preserve.
    assert_eq!(LineEndings::detect(b"a\rb"), None);
  }

  #[test]
  fn an_even_split_settles_on_lf() {
    assert_eq!(LineEndings::detect(b"a\r\nb\nc"), Some(LineEndings::Lf));
  }
}
