use xrf_cli_core::command::{CommandGroup, GenericCommand};

use crate::docs;

/// The `docs` domain and its operations.
pub(crate) struct DocsGroup;

impl DocsGroup {
  /// Declares the group for dispatch and `docs generate`.
  pub(crate) fn declare() -> CommandGroup {
    CommandGroup {
      slug: "docs",
      label: "Docs",
      about: "CLI documentation tools",
      commands: vec![docs::generate::GenerateCommand::new_box()],
    }
  }
}
