use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `xray-gamedata` domain.
pub struct GamedataGroup;

impl GamedataGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "xray-gamedata",
      label: "X-Ray gamedata",
      about: "List, check, compare, decompile and compile the unpacked files of a game",
      category: Some(CommandCategory::Archives),
      commands: vec![
        crate::compare::CompareCommand::new_box(),
        crate::compile::CompileCommand::new_box(),
        crate::decompile::DecompileCommand::new_box(),
        crate::list::ListCommand::new_box(),
        crate::verify::VerifyCommand::new_box(),
      ],
    }
  }
}
