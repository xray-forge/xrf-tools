use std::collections::BTreeMap;

use xrf_typescript::swc_common::BytePos;
use xrf_typescript::swc_common::comments::{CommentKind, Comments};

use crate::manifest::ExternDocumentation;

/// Parses JSDoc comments associated with one TypeScript source file.
pub(crate) struct JsDocParser<'a> {
  comments: &'a dyn Comments,
}

impl<'a> JsDocParser<'a> {
  /// The tag a parameter's description is written under.
  const PARAM_TAG: &'static str = "@param";

  /// The tag the return's description is written under.
  const RETURNS_TAG: &'static str = "@returns";

  /// Create a parser over the comment store associated with one TypeScript source.
  pub(crate) fn new(comments: &'a dyn Comments) -> Self {
    Self { comments }
  }

  /// Read a leading JSDoc block into the manifest documentation fields.
  ///
  /// Empty descriptions and `@returns` tags are omitted from the result.
  pub(crate) fn parse(&self, position: BytePos) -> Option<ExternDocumentation> {
    let raw: String = self.read_raw(position)?;
    let description: Option<String> = Self::read_description(&raw);
    let returns: Option<String> = Self::list_tags(&raw, Self::RETURNS_TAG)
      .into_iter()
      .next()
      .filter(|text| !text.is_empty());

    (description.is_some() || returns.is_some()).then_some(ExternDocumentation { description, returns })
  }

  /// Read documented parameter descriptions from a leading JSDoc block.
  ///
  /// Only `@param name description` entries with both a name and non-empty
  /// description are returned.
  pub(crate) fn parameter_docs(&self, position: BytePos) -> BTreeMap<String, String> {
    let Some(raw) = self.read_raw(position) else {
      return BTreeMap::new();
    };

    Self::list_tags(&raw, Self::PARAM_TAG)
      .iter()
      .filter_map(|text| {
        let (name, description) = text.split_once(char::is_whitespace)?;
        let description: String = Self::normalize_text(description);

        (!description.is_empty()).then(|| (name.into(), description))
      })
      .collect()
  }

  /// The JSDoc block nearest above a position, without its delimiters.
  ///
  /// Any other comment above a declaration, a linter's directive or a plain `/* ... */`, documents nothing, and of
  /// two JSDoc blocks the first is something else's, such as the file's own header. TypeScript reads them the same.
  fn read_raw(&self, position: BytePos) -> Option<String> {
    self
      .comments
      .get_leading(position)?
      .into_iter()
      .rfind(|comment| comment.kind == CommentKind::Block && comment.text.starts_with('*'))
      .map(|comment| comment.text.to_string())
  }

  /// The text before the first tag.
  fn read_description(raw: &str) -> Option<String> {
    let lines: Vec<String> = Self::list_lines(raw)
      .into_iter()
      .take_while(|line| !line.starts_with('@'))
      .collect();
    let value: String = lines.join(Self::get_line_ending(raw)).trim().to_string();

    (!value.is_empty()).then_some(value)
  }

  /// The text of every use of a tag, each its own line and every line after it up to the next tag.
  fn list_tags(raw: &str, tag: &str) -> Vec<String> {
    let lines: Vec<String> = Self::list_lines(raw);
    let mut texts: Vec<String> = Vec::new();

    for (index, line) in lines.iter().enumerate() {
      let Some(first) = line.strip_prefix(tag) else {
        continue;
      };
      let text: Vec<&str> = std::iter::once(first)
        .chain(
          lines[index + 1..]
            .iter()
            .map(String::as_str)
            .take_while(|line| !line.starts_with('@')),
        )
        .collect();

      texts.push(Self::normalize_text(&text.join(Self::get_line_ending(raw))));
    }

    texts
  }

  /// Each line of a block with its `*` margin taken off.
  fn list_lines(raw: &str) -> Vec<String> {
    raw
      .lines()
      .map(|line| line.trim().trim_start_matches('*').trim().to_string())
      .collect()
  }

  /// The line ending the block is written with, which the joined text keeps.
  fn get_line_ending(raw: &str) -> &'static str {
    if raw.contains("\r\n") { "\r\n" } else { "\n" }
  }

  /// A tag's text without the `-` that separates it from the name.
  fn normalize_text(value: &str) -> String {
    value.trim().trim_start_matches('-').trim().to_string()
  }
}
