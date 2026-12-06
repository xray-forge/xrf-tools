use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `gamedata` domain and the operations it exposes.
pub struct GamedataGroup;

impl GamedataGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "gamedata",
      label: "Gamedata",
      about: "Assembled gamedata tools",
      commands: vec![
        crate::list::ListCommand::new_box(),
        crate::verify::VerifyCommand::new_box(),
      ],
    }
  }
}
