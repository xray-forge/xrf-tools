use super::prose::Prose;
use crate::docs::generate::reference::ArgumentReference;

/// Section of a page that describes one argument and has its own address.
pub(super) struct ArgumentEntry;

impl ArgumentEntry {
  /// Renders `arguments` under a heading `title`, or nothing when there are none.
  pub(super) fn render_section<'a>(title: &str, arguments: impl Iterator<Item = &'a ArgumentReference>) -> String {
    let entries: String = arguments.map(|argument| Self::render(argument, "###")).collect();

    if entries.is_empty() {
      entries
    } else {
      format!("\n## {title}\n{entries}")
    }
  }

  /// Renders an entry under a heading of the level `heading`.
  pub(super) fn render(argument: &ArgumentReference, heading: &str) -> String {
    let mut entry: String = format!("\n{heading} `{}` {{#{}}}\n", argument.display, argument.id);

    if argument.is_required {
      entry.push_str("\nRequired.\n");
    }

    if let Some(default) = &argument.default_value {
      entry.push_str(&format!("\nDefault: `{default}`.\n"));
    }

    if let Some(help) = &argument.help {
      entry.push_str(&format!("\n{}\n", Prose::render(help)));
    }

    entry.push_str(&Self::render_values(argument));

    entry
  }

  /// Renders the allowed values: a list when any is explained, or else one line.
  fn render_values(argument: &ArgumentReference) -> String {
    if argument.values.is_empty() {
      return String::new();
    }

    if argument.values.iter().all(|value| value.help.is_none()) {
      let names: Vec<String> = argument
        .values
        .iter()
        .map(|value| format!("`{}`", value.name))
        .collect();

      return format!("\nValues: {}.\n", names.join(", "));
    }

    let items: String = argument
      .values
      .iter()
      .map(|value| match &value.help {
        Some(help) => format!("- `{}`: {}\n", value.name, Prose::render(help)),
        None => format!("- `{}`\n", value.name),
      })
      .collect();

    format!("\nValues:\n\n{items}")
  }
}
