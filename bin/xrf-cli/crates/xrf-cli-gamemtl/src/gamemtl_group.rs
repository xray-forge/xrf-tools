use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `gamemtl` domain and the operations it exposes.
pub struct GameMtlGroup;

impl GameMtlGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "gamemtl",
      label: "Game materials",
      about: "Game material library tools",
      commands: vec![crate::info::InfoCommand::new_box()],
    }
  }
}
