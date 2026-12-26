use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// Command group of the `gamemtl` domain.
pub struct GameMtlGroup;

impl GameMtlGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "gamemtl",
      label: "Game materials",
      about: "Game material library tools",
      commands: vec![crate::info::InfoCommand::new_box()],
    }
  }
}
