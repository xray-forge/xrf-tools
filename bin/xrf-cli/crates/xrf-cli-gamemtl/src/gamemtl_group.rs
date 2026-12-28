use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `gamemtl` domain.
pub struct GameMtlGroup;

impl GameMtlGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "gamemtl",
      label: "Game materials",
      about: "Inspect the library of game materials",
      category: Some(CommandCategory::Assets),
      commands: vec![crate::info::InfoCommand::new_box()],
    }
  }
}
