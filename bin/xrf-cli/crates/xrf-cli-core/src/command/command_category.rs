/// Category a command group is listed under in the documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandCategory {
  Archives,
  Configs,
  Assets,
  Levels,
  Support,
}

impl CommandCategory {
  /// Every category, in the order they are listed.
  pub const ALL: [Self; 5] = [Self::Archives, Self::Configs, Self::Assets, Self::Levels, Self::Support];

  /// Returns the heading above the category's groups.
  pub fn get_title(self) -> &'static str {
    match self {
      Self::Archives => "Archives and gamedata",
      Self::Configs => "Configs, dialogs and translations",
      Self::Assets => "Models, textures and icons",
      Self::Levels => "Levels",
      Self::Support => "Diagnostics and documentation",
    }
  }
}
