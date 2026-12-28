use xrf_cli_core::command::{CommandGroup, GenericCommand};

use crate::docs;

/// The internal `docs` domain and its operations.
pub(crate) struct DocsGroup;

impl DocsGroup {
  /// Declares the group for dispatch.
  pub(crate) fn declare() -> CommandGroup {
    CommandGroup {
      slug: "docs",
      label: "Docs",
      about: "Write the reference of every command as Markdown",
      category: None,
      commands: vec![docs::generate::GenerateCommand::new_box()],
    }
  }
}
