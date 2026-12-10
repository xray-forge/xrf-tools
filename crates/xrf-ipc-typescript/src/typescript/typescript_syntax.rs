use std::borrow::Cow;

use serde_json::Value;
use specta::datatype::Deprecated;

/// The fragments a generated declaration is written out of, in the shape Specta writes them.
pub(crate) struct TypeScriptSyntax;

impl TypeScriptSyntax {
  /// `docs` as a JSDoc block under `indent`, on one line where they are one line; nothing where there is neither a doc
  /// nor a deprecation.
  pub(crate) fn render_docs(docs: &str, deprecated: Option<&Deprecated>, indent: &str) -> String {
    let mut lines: Vec<String> = docs.lines().map(Self::escape_docs).collect();

    if let Some(deprecated) = deprecated {
      let note: &str = deprecated.note.as_deref().unwrap_or_default().trim();

      lines.extend(format!("@deprecated {note}").trim_end().lines().map(Self::escape_docs));
    } else if let [line] = lines.as_slice() {
      return format!("{indent}/** {line} */\n");
    }

    if lines.is_empty() {
      return String::new();
    }

    let body: String = lines
      .iter()
      .map(|line| {
        let separator: &str = if line.is_empty() { "" } else { " " };

        format!("{indent} *{separator}{line}\n")
      })
      .collect();

    format!("{indent}/**\n{body}{indent} */\n")
  }

  /// Source Specta rendered, with the space Rust keeps before a doc line's text dropped from each line of its doc
  /// comments: `/**  Text` and ` *  Text` read `/** Text` and ` * Text`.
  pub(crate) fn normalize_doc_indentation(source: &str) -> String {
    let mut normalized: String = String::with_capacity(source.len());

    for line in source.split_inclusive('\n') {
      let text: &str = line.trim_start();
      let indent: &str = &line[..line.len() - text.len()];

      // Only where a line opens: the same characters inside a string or further along a line are the text's own.
      match ["/** ", "* "]
        .iter()
        .find_map(|marker| Some((marker, text.strip_prefix(marker)?.strip_prefix(' ')?)))
      {
        Some((marker, documentation)) => normalized.extend([indent, marker, documentation]),
        None => normalized.push_str(line),
      }
    }

    normalized
  }

  /// `value` as a string literal.
  pub(crate) fn render_string(value: &str) -> String {
    Value::from(value).to_string()
  }

  /// A serialized value as a literal: JSON, with an object's keys left bare where they are identifiers, as the
  /// frontend's formatter would leave them.
  pub(crate) fn render_value(value: &Value) -> String {
    match value {
      Value::Object(fields) if fields.is_empty() => String::from("{}"),
      Value::Object(fields) => format!(
        "{{ {} }}",
        fields
          .iter()
          .map(|(key, field)| format!("{}: {}", Self::render_key(key), Self::render_value(field)))
          .collect::<Vec<String>>()
          .join(", ")
      ),
      Value::Array(elements) => format!(
        "[{}]",
        elements
          .iter()
          .map(Self::render_value)
          .collect::<Vec<String>>()
          .join(", ")
      ),
      scalar => scalar.to_string(),
    }
  }

  /// An object key, bare where it is an identifier and a string literal otherwise.
  fn render_key(key: &str) -> Cow<'_, str> {
    let mut characters = key.chars();
    let is_identifier: bool = characters
      .next()
      .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
      && characters.all(|rest| rest.is_ascii_alphanumeric() || rest == '_');

    if is_identifier {
      Cow::Borrowed(key)
    } else {
      Cow::Owned(Self::render_string(key))
    }
  }

  /// A line of documentation that cannot terminate the comment carrying it.
  fn escape_docs(line: &str) -> String {
    line.replace("*/", "*\\/")
  }
}

#[cfg(test)]
mod tests {
  use serde_json::json;

  use std::borrow::Cow;

  use specta::datatype::Deprecated;

  use super::TypeScriptSyntax;

  #[test]
  fn a_value_is_written_as_its_literal_with_bare_keys_where_they_can_be() {
    assert_eq!(
      TypeScriptSyntax::render_value(
        &json!({ "mostSteps": 7, "two words": [0.5, true, null, "a \"b\""], "empty": {} })
      ),
      "{ empty: {}, mostSteps: 7, \"two words\": [0.5, true, null, \"a \\\"b\\\"\"] }"
    );
  }

  #[test]
  fn documentation_cannot_terminate_the_comment_carrying_it() {
    assert_eq!(
      TypeScriptSyntax::escape_docs("ends a block with */ inside"),
      "ends a block with *\\/ inside"
    );
    assert_eq!(TypeScriptSyntax::escape_docs("plain prose"), "plain prose");
  }

  #[test]
  fn a_spelling_is_quoted_as_the_literal_it_crosses_as() {
    assert_eq!(TypeScriptSyntax::render_string("thm"), "\"thm\"");
    // Engine paths are spellings too, and a backslash that reached the output raw would escape what follows it.
    assert_eq!(TypeScriptSyntax::render_string("act\\arm"), "\"act\\\\arm\"");
    assert_eq!(TypeScriptSyntax::render_string("say \"no\""), "\"say \\\"no\\\"\"");
    assert_eq!(TypeScriptSyntax::render_string("two\nlines"), "\"two\\nlines\"");
  }

  #[test]
  fn a_deprecation_note_cannot_terminate_its_comment_nor_leave_it() {
    let mut deprecated: Deprecated = Deprecated::new();

    deprecated.note = Some(Cow::Borrowed("use */ the other,\nwhich stays"));

    assert_eq!(
      TypeScriptSyntax::render_docs(" Old.", Some(&deprecated), ""),
      "/**\n *  Old.\n * @deprecated use *\\/ the other,\n * which stays\n */\n"
    );
  }

  #[test]
  fn documentation_of_one_line_takes_one_and_of_more_a_block() {
    assert_eq!(TypeScriptSyntax::render_docs("", None, "  "), "");
    assert_eq!(TypeScriptSyntax::render_docs("One.", None, "  "), "  /** One. */\n");
    assert_eq!(
      TypeScriptSyntax::render_docs("One.\n\nTwo.", None, "  "),
      "  /**\n   * One.\n   *\n   * Two.\n   */\n"
    );
  }

  #[test]
  fn reduces_the_indentation_of_docs_and_leaves_a_string_as_it_is() {
    assert_eq!(
      TypeScriptSyntax::normalize_doc_indentation(
        "/**  One line. */\n\t/**\n\t *  Two *  stars,\n\t *    indented.\n\t */\nexport type A = \"a *  b\" | \"/**  c\";\n"
      ),
      "/** One line. */\n\t/**\n\t * Two *  stars,\n\t *   indented.\n\t */\nexport type A = \"a *  b\" | \"/**  c\";\n"
    );
  }
}
