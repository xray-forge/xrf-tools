use super::prose::Prose;
use crate::docs::generate::reference::GroupReference;

/// First page of a command group, which lists its commands.
pub(super) struct GroupPage;

impl GroupPage {
  pub(super) fn render(group: &GroupReference) -> String {
    let rows: String = group
      .commands
      .iter()
      .map(|command| {
        format!(
          "| [`{0}`](./{0}.md) | {1} |\n",
          command.name,
          Prose::render_summary(&command.about)
        )
      })
      .collect();

    format!(
      "# {} commands\n\n{}\n\n```txt\nxrf-cli {} <command> [options]\n```\n\n\
       | Command | Purpose |\n| ------- | ------- |\n{rows}",
      group.label,
      Prose::render(group.about),
      group.slug
    )
  }
}
