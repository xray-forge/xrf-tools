use serde::Serialize;
use xrf_cli_core::command::{CommandCategory, CommandGroup};
use xrf_error::{XrfError, XrfResult};

use super::{ArgumentDescription, CommandDescription, GroupDescription};

/// Description of the whole CLI, from which the documentation site writes its pages.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CliDescription {
  /// Titles of the categories that groups are listed under, in order.
  pub categories: Vec<&'static str>,
  /// Options every command takes, which the commands themselves leave out.
  pub shared_options: Vec<ArgumentDescription>,
  pub groups: Vec<GroupDescription>,
}

impl CliDescription {
  /// Describes `groups`, without the internal ones.
  pub(crate) fn new(groups: &[CommandGroup]) -> Self {
    Self {
      categories: CommandCategory::ALL
        .iter()
        .map(|category| category.get_title())
        .collect(),
      shared_options: CommandDescription::list_shared_arguments(),
      groups: groups
        .iter()
        .filter(|group| !group.is_internal())
        .map(GroupDescription::from)
        .collect(),
    }
  }

  /// Formats the description as indented JSON, with a line break at the end.
  ///
  /// # Errors
  ///
  /// Returns an error when the description cannot be written as JSON.
  pub(crate) fn to_json(&self) -> XrfResult<String> {
    serde_json::to_string_pretty(self)
      .map(|json| format!("{json}\n"))
      .map_err(|error| XrfError::serialization(format!("CLI description did not serialise: {error}")))
  }
}

#[cfg(test)]
mod tests {
  use std::path::Path;

  use xrf_error::XrfResult;
  use xrf_testing::SnapshotFile;

  use super::CliDescription;
  use crate::command_registry::CommandRegistry;
  use crate::docs::DocsGroup;

  #[test]
  fn the_documentation_site_has_the_description_of_this_build() -> XrfResult {
    SnapshotFile::new(
      Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/xrf-docs/descriptions/cli.json"),
      CliDescription::new(&CommandRegistry::list_all()).to_json()?,
    )
    .keep();

    Ok(())
  }

  #[test]
  fn leaves_out_an_internal_group() {
    assert!(CliDescription::new(&[DocsGroup::declare()]).groups.is_empty());
  }
}
