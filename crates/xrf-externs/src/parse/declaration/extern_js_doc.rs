use std::collections::BTreeMap;

use xrf_typescript::swc_common::BytePos;
use xrf_typescript::swc_common::comments::{CommentKind, Comments};

use crate::manifest::ExternDocumentation;

/// What the JSDoc block above a declaration says about it.
#[derive(Clone, Default)]
pub(crate) struct ExternJsDoc {
  /// The description and the return, or `None` where the block states neither.
  pub documentation: Option<ExternDocumentation>,
  /// Each described parameter by its name.
  pub parameters: BTreeMap<String, String>,
}

impl ExternJsDoc {
  /// The tag a parameter's description is written under.
  const PARAM_TAG: &'static str = "@param";

  /// The tag the return's description is written under.
  const RETURNS_TAG: &'static str = "@returns";

  /// Read the JSDoc block nearest above a position, which is empty where there is none.
  ///
  /// Any other comment above a declaration, a linter's directive or a plain `/* ... */`, documents nothing, and of
  /// two JSDoc blocks the first is something else's, such as the file's own header. TypeScript reads them the same.
  pub(crate) fn read(comments: &dyn Comments, position: BytePos) -> Self {
    comments
      .get_leading(position)
      .into_iter()
      .flatten()
      .rfind(|comment| comment.kind == CommentKind::Block && comment.text.starts_with('*'))
      .map_or_else(Self::default, |comment| Self::parse(&comment.text))
  }

  /// Parse a block without its delimiters. A description, return or parameter that says nothing is left out.
  fn parse(raw: &str) -> Self {
    let description: Option<String> = Self::read_description(raw);
    let returns: Option<String> = Self::list_tags(raw, Self::RETURNS_TAG)
      .into_iter()
      .next()
      .filter(|text| !text.is_empty());

    Self {
      documentation: (description.is_some() || returns.is_some())
        .then_some(ExternDocumentation { description, returns }),
      parameters: Self::list_tags(raw, Self::PARAM_TAG)
        .iter()
        .filter_map(|text| {
          let (name, description) = text.split_once(char::is_whitespace)?;
          let description: String = Self::normalize_text(description);

          (!description.is_empty()).then(|| (name.into(), description))
        })
        .collect(),
    }
  }

  /// This block, with what it leaves out taken from the one around it: an object's property is documented by its
  /// object's call where it says nothing of its own.
  pub(crate) fn or_inherit(self, outer: &Self) -> Self {
    Self {
      documentation: self.documentation.or_else(|| outer.documentation.clone()),
      parameters: if self.parameters.is_empty() {
        outer.parameters.clone()
      } else {
        self.parameters
      },
    }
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
