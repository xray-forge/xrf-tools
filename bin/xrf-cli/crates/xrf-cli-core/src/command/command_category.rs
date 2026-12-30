/// Category a command group is listed under in the documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandCategory {
  Archives,
  Configs,
  Assets,
  Levels,
  Diagnostics,
}

impl CommandCategory {
  /// Every category, in the order they are listed.
  pub const ALL: [Self; 5] = [
    Self::Archives,
    Self::Configs,
    Self::Assets,
    Self::Levels,
    Self::Diagnostics,
  ];

  /// Returns the heading above the category's groups.
  pub fn get_title(self) -> &'static str {
    match self {
      Self::Archives => "Archives and gamedata",
      Self::Configs => "Configs, dialogs and translations",
      Self::Assets => "Models, textures, icons and sounds",
      Self::Levels => "Levels",
      Self::Diagnostics => "Diagnostics",
    }
  }
}
