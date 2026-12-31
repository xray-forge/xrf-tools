use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `level` domain.
pub struct LevelGroup;

impl LevelGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "level",
      label: "Level",
      about: "Draw maps of levels",
      category: Some(CommandCategory::Levels),
      commands: vec![crate::render_map::RenderMapCommand::new_box()],
    }
  }
}
