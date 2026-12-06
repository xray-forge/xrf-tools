use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `level` domain and the operations it exposes.
pub struct LevelGroup;

impl LevelGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "level",
      label: "Level",
      about: "Compiled level tools",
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
