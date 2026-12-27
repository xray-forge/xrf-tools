use crate::source::definition_record_field::DefinitionRecordField;

/// Record of a numbered list written on one line: `{ attribute = health, bones = [head, neck] }`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DefinitionRecord<'a> {
  pub(crate) fields: Vec<DefinitionRecordField<'a>>,
}

impl<'a> DefinitionRecord<'a> {
  /// Marks that follow the brace of a condlist in X-Ray's configs: `{+info -info =check !check ~50}`.
  const CONDLIST_MARKS: [char; 5] = ['+', '-', '=', '!', '~'];

  /// Returns whether `text` is written as a record, which a text in quotes never is.
  pub(crate) fn is_record(text: &str) -> bool {
    text.starts_with('{')
  }

  /// Parses `text`, which [`Self::is_record`].
  ///
  /// # Errors
  ///
  /// Returns the reason it does not parse, phrased with the record as its subject.
  pub(crate) fn parse(text: &'a str) -> Result<Self, String> {
    let text: &str = text.strip_prefix('{').unwrap_or(text).trim_start();

    if text.starts_with(Self::CONDLIST_MARKS) {
      return Err(String::from(
        "is a condlist of X-Ray's configs, which no definition reads",
      ));
    }

    let Some(text) = text.strip_suffix('}') else {
      return Err(String::from(
        "does not end with '}': a record is one whole line, and ';' or '//' in it starts a comment",
      ));
    };

    if text.trim().is_empty() {
      return Err(String::from("holds no field: write '{ name = value }'"));
    }

    Ok(Self {
      fields: Self::split_fields(text)?
        .into_iter()
        .map(DefinitionRecordField::parse)
        .collect::<Result<_, _>>()?,
    })
  }

  /// Splits `text` into trimmed fields at each comma outside quotes and brackets.
  fn split_fields(text: &str) -> Result<Vec<&str>, String> {
    let mut fields: Vec<&str> = Vec::new();
    let mut start: usize = 0;
    let mut is_quoted: bool = false;
    // The closing bracket awaited for each open one, the innermost last.
    let mut awaited: Vec<char> = Vec::new();

    for (index, symbol) in text.char_indices() {
      match symbol {
        '"' => is_quoted = !is_quoted,
        _ if is_quoted => {}
        '{' | '}' => {
          return Err(String::from(
            "holds another brace: a record inside it takes lines of its own, and a text with a brace takes quotes",
          ));
        }
        '(' => awaited.push(')'),
        '[' => awaited.push(']'),
        ')' | ']' => {
          if awaited.pop() != Some(symbol) {
            return Err(format!("has a '{symbol}' that closes nothing"));
          }
        }
        ',' if awaited.is_empty() => {
          fields.push(text[start..index].trim());
          start = index + 1;
        }
        _ => {}
      }
    }

    if let Some(symbol) = awaited.last() {
      return Err(format!("lacks a '{symbol}'"));
    }

    fields.push(text[start..].trim());

    Ok(fields)
  }
}
