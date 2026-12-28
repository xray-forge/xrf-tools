use xrf_cli_core::command::CommandCategory;

use super::prose::Prose;
use crate::docs::generate::reference::GroupReference;

/// List of the command groups by category, which the CLI's first page includes.
pub(super) struct CommandGroupsPage;

impl CommandGroupsPage {
  /// Renders a section for each category, leaving out one without groups.
  pub(super) fn render(groups: &[GroupReference]) -> String {
    CommandCategory::ALL
      .iter()
      .filter_map(|category| Self::render_category(*category, groups))
      .collect::<Vec<String>>()
      .join("\n")
  }

  fn render_category(category: CommandCategory, groups: &[GroupReference]) -> Option<String> {
    let rows: String = groups
      .iter()
      .filter(|group| group.category == Some(category))
      .map(|group| {
        format!(
          "| [`{0}`](./{0}/index.md) | {1} |\n",
          group.slug,
          Prose::render_summary(group.about)
        )
      })
      .collect();

    (!rows.is_empty()).then(|| {
      format!(
        "## {}\n\n| Group | Purpose |\n| ----- | ------- |\n{rows}",
        category.get_title()
      )
    })
  }
}

#[cfg(test)]
mod tests {
  use xrf_cli_core::command::CommandCategory;

  use super::CommandGroupsPage;
  use crate::docs::generate::reference::GroupReference;

  fn create_group(slug: &'static str, category: CommandCategory) -> GroupReference {
    GroupReference {
      slug,
      label: "Example",
      about: "Read <name>",
      category: Some(category),
      commands: Vec::new(),
    }
  }

  #[test]
  fn lists_groups_under_their_categories_in_category_order() {
    assert_eq!(
      CommandGroupsPage::render(&[
        create_group("level", CommandCategory::Levels),
        create_group("archive", CommandCategory::Archives),
      ]),
      "\
## Archives and gamedata

| Group | Purpose |
| ----- | ------- |
| [`archive`](./archive/index.md) | Read `<name>` |

## Levels

| Group | Purpose |
| ----- | ------- |
| [`level`](./level/index.md) | Read `<name>` |
"
    );
  }
}
