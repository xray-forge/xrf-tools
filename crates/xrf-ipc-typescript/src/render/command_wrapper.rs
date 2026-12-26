use xrf_text::format_camel_case;

use crate::collected::CommandParameter;

/// Generated function that calls one command or route.
pub(crate) struct CommandWrapper {
  /// Rust name of the command or route, such as `open_level`.
  pub name: String,
  /// Indented JSDoc with a trailing newline, or empty.
  pub docs: String,
  pub parameters: Vec<CommandParameter>,
  /// Return type annotation, empty when the call's own type argument gives it.
  pub returns: &'static str,
  /// Expression the function returns.
  pub call: String,
}

impl CommandWrapper {
  /// Converts a Rust name to its enum member, such as `open_level` to `OPEN_LEVEL`.
  pub(crate) fn member(name: &str) -> String {
    name.to_uppercase()
  }

  /// Converts a Rust name to its key in the object of wrappers, such as `open_level` to `openLevel`.
  pub(crate) fn key(name: &str) -> String {
    format_camel_case(name)
  }

  /// Renders the parameter names in order as object shorthand, such as `sessionId, jobId`.
  pub(crate) fn render_payload(parameters: &[CommandParameter]) -> String {
    parameters
      .iter()
      .map(|parameter| parameter.name.as_str())
      .collect::<Vec<&str>>()
      .join(", ")
  }

  /// Renders the wrapper as a field of its module's object.
  pub(crate) fn render(&self) -> String {
    let parameters: Vec<String> = self
      .parameters
      .iter()
      .map(|parameter| format!("{}: {}", parameter.name, parameter.type_name))
      .collect();

    format!(
      "{}  {}: ({}){} => {},\n",
      self.docs,
      Self::key(&self.name),
      parameters.join(", "),
      self.returns,
      self.call
    )
  }
}

#[cfg(test)]
mod tests {
  use super::CommandWrapper;

  #[test]
  fn a_command_name_becomes_a_member_and_a_wrapper_key() {
    assert_eq!(
      CommandWrapper::member("describe_console_defaults"),
      "DESCRIBE_CONSOLE_DEFAULTS"
    );
    assert_eq!(
      CommandWrapper::key("describe_console_defaults"),
      "describeConsoleDefaults"
    );
  }
}
