use xrf_collections::BTreeMap;
use xrf_typescript::swc_common::BytePos;
use xrf_typescript::swc_common::comments::{CommentKind, Comments};

use crate::manifest::ExternDocumentation;

/// Contents of the JSDoc block above a declaration.
#[derive(Clone, Default)]
pub(crate) struct ExternJsDoc {
  /// Description and return text, or `None` when the block has neither.
  pub documentation: Option<ExternDocumentation>,
  /// Description of each documented parameter, by name.
  pub parameters: BTreeMap<String, String>,
}

impl ExternJsDoc {
  /// Tag before a parameter's description.
  const PARAM_TAG: &'static str = "@param";

  /// Tag before the return's description.
  const RETURNS_TAG: &'static str = "@returns";

  /// Reads the JSDoc block nearest above a position, or an empty one when there is none.
  ///
  /// As in TypeScript, other comments document nothing, and of two JSDoc blocks the first belongs to something else,
  /// such as the file's header.
  pub(crate) fn read(comments: &dyn Comments, position: BytePos) -> Self {
    comments
      .get_leading(position)
      .into_iter()
      .flatten()
      .rfind(|comment| comment.kind == CommentKind::Block && comment.text.starts_with('*'))
      .map_or_else(Self::default, |comment| Self::parse(&comment.text))
  }

  /// Parses a block without its delimiters, leaving out an empty description, return or parameter.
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

  /// Fills what this block leaves out from `outer`, as an object's property inherits from its object's call.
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

  /// Returns the text before the first tag.
  fn read_description(raw: &str) -> Option<String> {
    let lines: Vec<String> = Self::list_lines(raw)
      .into_iter()
      .take_while(|line| !line.starts_with('@'))
      .collect();
    let value: String = lines.join(Self::get_line_ending(raw)).trim().to_string();

    (!value.is_empty()).then_some(value)
  }

  /// Returns the text of every use of a tag, each up to the next tag.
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

  /// Returns the lines of a block without their `*` margin.
  fn list_lines(raw: &str) -> Vec<String> {
    raw
      .lines()
      .map(|line| line.trim().trim_start_matches('*').trim().to_string())
      .collect()
  }

  /// Returns the line ending of the block, which the joined text keeps.
  fn get_line_ending(raw: &str) -> &'static str {
    if raw.contains("\r\n") { "\r\n" } else { "\n" }
  }

  /// Strips the `-` that separates a tag's text from the name.
  fn normalize_text(value: &str) -> String {
    value.trim().trim_start_matches('-').trim().to_string()
  }
}
