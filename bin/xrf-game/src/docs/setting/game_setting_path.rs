use xrf_game_wire::GameSettingDescription;

/// Place of a setting among the pages, from its dotted path.
pub(crate) struct GameSettingPath<'a> {
  /// First word of the path.
  pub group: &'a str,
  /// Next word: a section of the group, or the setting itself.
  pub name: &'a str,
  pub is_section: bool,
}

impl<'a> From<&'a GameSettingDescription> for GameSettingPath<'a> {
  fn from(setting: &'a GameSettingDescription) -> Self {
    let path: &str = &setting.name;
    let (group, rest): (&str, &str) = path.split_once('.').unwrap_or((path, path));

    match rest.split_once('.') {
      Some((name, _)) => Self {
        group,
        name,
        is_section: true,
      },
      None => Self {
        group,
        name: rest,
        is_section: false,
      },
    }
  }
}
