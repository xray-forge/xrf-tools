/// Entered console line: a command or variable name, then the trimmed rest, with list commas and spaces kept.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsoleLine<'a> {
  pub name: &'a str,
  /// Text after the name, if any.
  pub argument: Option<&'a str>,
}

impl<'a> ConsoleLine<'a> {
  /// Parses `text`; `None` when blank.
  pub fn parse(text: &'a str) -> Option<Self> {
    let text: &str = text.trim();

    if text.is_empty() {
      return None;
    }

    Some(match text.split_once(char::is_whitespace) {
      Some((name, argument)) => Self {
        name,
        argument: Some(argument.trim()),
      },
      None => Self {
        name: text,
        argument: None,
      },
    })
  }
}
