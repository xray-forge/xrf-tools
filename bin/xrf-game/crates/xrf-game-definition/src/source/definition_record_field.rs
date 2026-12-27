/// Field of a record written on one line.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct DefinitionRecordField<'a> {
  pub(crate) name: &'a str,
  /// Value as a line of its own would hold it, so a list has lost its square brackets.
  pub(crate) text: &'a str,
  /// Whether the value stood in square brackets.
  pub(crate) is_bracketed: bool,
}

impl<'a> DefinitionRecordField<'a> {
  /// Parses `text`, already trimmed: `rate = 570` or `modes = [single, automatic]`.
  ///
  /// # Errors
  ///
  /// Returns the reason it is no field, phrased with the record as its subject.
  pub(crate) fn parse(text: &'a str) -> Result<Self, String> {
    if text.is_empty() {
      return Err(String::from("has a comma with nothing beside it"));
    }

    let Some((name, value)) = text.split_once('=') else {
      return Err(format!(
        "holds '{text}' with no '=': write 'name = value', and a list in square brackets, 'name = [one, two]'"
      ));
    };
    let name: &str = name.trim();
    let value: &str = value.trim();

    let list: Option<&str> = value.strip_prefix('[');

    Ok(Self {
      name,
      text: match list {
        Some(list) => Self::parse_list(name, list)?,
        None => value,
      },
      is_bracketed: list.is_some(),
    })
  }

  /// Returns the items of `list`, the text after a list's opening bracket.
  fn parse_list(name: &str, list: &'a str) -> Result<&'a str, String> {
    list
      .strip_suffix(']')
      // Every second piece between quotes is outside them.
      .filter(|items| !items.split('"').step_by(2).any(|piece| piece.contains(['[', ']'])))
      .map(str::trim)
      .ok_or_else(|| format!("holds '{name}', which is not one list of plain values in square brackets"))
  }
}
