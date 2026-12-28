use std::fmt::Write;

use xrf_collections::BTreeMap;
use xrf_fs::GeneratedFile;
use xrf_game_wire::{GameSettingDescription, GameSettingsDescription};

use crate::docs::entry::game_docs_entry::GameDocsEntry;
use crate::docs::game_docs::GameDocs;
use crate::docs::game_docs_text::GameDocsText;
use crate::docs::setting::game_setting_entry::GameSettingEntry;
use crate::docs::setting::game_setting_path::GameSettingPath;

/// Pages of the settings, under `settings/`.
pub(crate) struct GameSettingsPages<'a> {
  description: &'a GameSettingsDescription,
  /// Settings of each group, the first word of their paths, in the game's order.
  groups: BTreeMap<&'a str, Vec<&'a GameSettingDescription>>,
}

impl<'a> GameSettingsPages<'a> {
  /// Group that is too large for one page, so each section of it has its own.
  const SPLIT_GROUP: &'static str = "view";

  const INTRODUCTION: &'static str = "# Settings

A setting is written by its path:

- in the settings file;
- in the [console](../console/index.md), as `view.shadows.resolution 2048`; the path alone shows its value;
- on the command line, as [`--set view.shadows.resolution=2048`](../command-line/shared-options.md#set).

A number past its bounds is held to the nearest one. The values of a list are separated by commas. A flag may also be
`on`, `off`, `yes`, `no`, `1` or `0`.
";

  pub(crate) fn list(description: &'a GameSettingsDescription) -> Vec<GeneratedFile> {
    let mut groups: BTreeMap<&str, Vec<&GameSettingDescription>> = BTreeMap::new();

    for setting in &description.settings {
      groups
        .entry(GameSettingPath::from(setting).group)
        .or_default()
        .push(setting);
    }

    let pages: Self = Self { description, groups };
    let mut files: Vec<GeneratedFile> = vec![GameDocs::create_page("settings/index.md", &pages.write_index())];

    for (group, settings) in &pages.groups {
      if *group == Self::SPLIT_GROUP {
        files.extend(pages.list_sections(group, settings));
      } else {
        files.push(GameDocs::create_page(
          &format!("settings/{group}.md"),
          &pages.write_page(group, settings, ""),
        ));
      }
    }

    files
  }

  /// Lists the pages of `group`: one for each section, after the page of the settings in none.
  fn list_sections(&self, group: &str, settings: &[&'a GameSettingDescription]) -> Vec<GeneratedFile> {
    let mut direct: Vec<&GameSettingDescription> = Vec::new();
    let mut sections: BTreeMap<&str, Vec<&GameSettingDescription>> = BTreeMap::new();

    for setting in settings {
      let GameSettingPath { name, is_section, .. } = GameSettingPath::from(*setting);

      if is_section {
        sections.entry(name).or_default().push(setting);
      } else {
        direct.push(setting);
      }
    }

    let links: Vec<String> = sections
      .keys()
      .map(|section| GameDocsText::format_link(section, &format!("./{section}.md")))
      .collect();
    let links: String = format!("\nEach section of the group has a page: {}.\n", links.join(", "));
    let mut files: Vec<GeneratedFile> = vec![GameDocs::create_page(
      &format!("settings/{group}/index.md"),
      &self.write_page(group, &direct, &links),
    )];

    files.extend(sections.iter().map(|(section, settings)| {
      GameDocs::create_page(
        &format!("settings/{group}/{section}.md"),
        &self.write_page(&format!("{group}.{section}"), settings, ""),
      )
    }));

    files
  }

  fn write_index(&self) -> String {
    let GameSettingsDescription {
      presets,
      default_preset,
      ..
    } = self.description;
    let mut page: String = format!(
      "{}\nDefaults come from the [preset](../command-line/shared-options.md#preset): {}. Without a choice, the game \
       uses `{default_preset}`. Where their defaults differ, each is named.\n\n| Group | Settings and sections |\n| --- \
       | --- |\n",
      Self::INTRODUCTION,
      GameDocsText::format_words(presets.iter().map(String::as_str)),
    );

    for (group, settings) in &self.groups {
      let is_split: bool = *group == Self::SPLIT_GROUP;
      let mut names: Vec<&str> = Vec::new();
      let mut links: Vec<String> = Vec::new();

      for setting in settings {
        let GameSettingPath { name, is_section, .. } = GameSettingPath::from(*setting);

        if names.contains(&name) {
          continue;
        }

        names.push(name);
        links.push(GameDocsText::format_link(
          name,
          &match (is_split, is_section) {
            (true, true) => format!("./{group}/{name}.md"),
            (true, false) => format!("./{group}/index.md#{}", setting.name),
            (false, _) => format!("./{group}.md#{}", setting.name),
          },
        ));
      }

      let page_path: String = if is_split {
        format!("./{group}/index.md")
      } else {
        format!("./{group}.md")
      };

      // Writing to a `String` never fails.
      let _ = writeln!(
        page,
        "| {} | {} |",
        GameDocsText::format_link(group, &page_path),
        links.join(", ")
      );
    }

    page
  }

  /// Writes the page of the settings under `path`, with `text` after its title.
  fn write_page(&self, path: &str, settings: &[&GameSettingDescription], text: &str) -> String {
    let entries: Vec<GameDocsEntry> = settings
      .iter()
      .map(|setting| GameSettingEntry::create(setting, &self.description.presets))
      .collect();
    let mut page: String = format!("# `{path}` settings\n{text}");

    page.push_str(&GameDocsEntry::write_index(
      "Setting",
      &entries.iter().collect::<Vec<_>>(),
    ));
    page.extend(entries.iter().map(|entry| entry.write(2)));

    page
  }
}
