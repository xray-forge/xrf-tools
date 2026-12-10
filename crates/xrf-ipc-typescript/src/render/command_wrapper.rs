use xrf_text::format_camel_case;

use crate::collected::CommandParameter;

/// One wrapper of a command module: the function a page calls for a command or a route.
pub(crate) struct CommandWrapper {
  /// What it wraps, by its Rust name (`open_level`).
  pub name: String,
  /// Its JSDoc, indented and ending its line, empty for none.
  pub docs: String,
  pub parameters: Vec<CommandParameter>,
  /// The annotation of what it answers, empty where the call's own type argument says it.
  pub returns: &'static str,
  /// The expression it answers.
  pub call: String,
}

impl CommandWrapper {
  /// The enum member naming `name` (`open_level` is `OPEN_LEVEL`).
  pub(crate) fn member(name: &str) -> String {
    name.to_uppercase()
  }

  /// The key wrapping `name` in its module's object (`open_level` is `openLevel`).
  pub(crate) fn key(name: &str) -> String {
    format_camel_case(name)
  }

  /// The object shorthand passing `parameters` on, in order: `sessionId, jobId`.
  pub(crate) fn render_payload(parameters: &[CommandParameter]) -> String {
    parameters
      .iter()
      .map(|parameter| parameter.name.as_str())
      .collect::<Vec<&str>>()
      .join(", ")
  }

  /// The wrapper as a field of its module's object.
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
