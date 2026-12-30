use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `xray-level` domain.
pub struct LevelGroup;

impl LevelGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "xray-level",
      label: "X-Ray level",
      about: "Inspect, check, decompile, build and compile levels",
      category: Some(CommandCategory::Levels),
      commands: vec![
        crate::albedo::AlbedoCommand::new_box(),
        crate::build::BuildCommand::new_box(),
        crate::compile::CompileCommand::new_box(),
        crate::decompile::DecompileCommand::new_box(),
        crate::info::InfoCommand::new_box(),
        crate::materials::MaterialsCommand::new_box(),
        crate::verify::VerifyCommand::new_box(),
      ],
    }
  }
}
