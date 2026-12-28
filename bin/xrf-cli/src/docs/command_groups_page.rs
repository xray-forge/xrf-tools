use xrf_cli_core::command::{CommandCategory, CommandGroup};
use xrf_text::Markdown;

/// Part of the documentation site that lists the command groups by category.
pub(crate) struct CommandGroupsPage;

impl CommandGroupsPage {
  const HEADER: &str =
    "<!-- Generated from the command groups of `xrf-cli`. Do not edit: run `cargo make generate-docs`. -->";

  /// Renders a section for each category, leaving out one without groups.
  pub(crate) fn render(groups: &[CommandGroup]) -> String {
    let sections: String = CommandCategory::ALL
      .iter()
      .filter_map(|category| Self::render_category(*category, groups))
      .collect();

    format!("{}\n{sections}", Self::HEADER)
  }

  fn render_category(category: CommandCategory, groups: &[CommandGroup]) -> Option<String> {
    let rows: String = groups
      .iter()
      .filter(|group| group.category == category)
      .map(|group| format!("| `{}` | {} |\n", group.slug, Markdown::escape_prose_cell(group.about)))
      .collect();

    (!rows.is_empty()).then(|| {
      format!(
        "\n## {}\n\n| Group | Purpose |\n| ----- | ------- |\n{rows}",
        category.get_title()
      )
    })
  }
}

mod tests {
  use std::path::PathBuf;

  use xrf_cli_core::command::{CommandCategory, CommandGroup};
  use xrf_testing::SnapshotFile;

  use super::CommandGroupsPage;
  use crate::command_registry::CommandRegistry;

  fn create_group(slug: &'static str, category: CommandCategory) -> CommandGroup {
    CommandGroup {
      slug,
      label: "Example",
      about: "Read <name>",
      category,
      commands: Vec::new(),
    }
  }

  #[test]
  fn lists_groups_under_their_categories_in_category_order() {
    let page: String = CommandGroupsPage::render(&[
      create_group("level", CommandCategory::Levels),
      create_group("archive", CommandCategory::Archives),
    ]);

    assert_eq!(
      page,
      format!(
        "{}\n\n\
         ## Archives and gamedata\n\n| Group | Purpose |\n| ----- | ------- |\n| `archive` | Read &lt;name&gt; |\n\n\
         ## Levels\n\n| Group | Purpose |\n| ----- | ------- |\n| `level` | Read &lt;name&gt; |\n",
        CommandGroupsPage::HEADER
      )
    );
  }

  #[test]
  fn keeps_the_site_page_as_rendered() {
    let path: PathBuf =
      PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packages/xrf-docs/generated/cli/command-groups.md");

    SnapshotFile::new(path, CommandGroupsPage::render(&CommandRegistry::list_all())).keep();
  }
}
