use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `xray-object` domain, the SDK's editable objects.
pub struct ObjectGroup;

impl ObjectGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "xray-object",
      label: "X-Ray object",
      about: "Compile, decompile and check editable SDK objects",
      category: Some(CommandCategory::Assets),
      commands: vec![
        crate::compile::CompileCommand::new_box(),
        crate::decompile::DecompileCommand::new_box(),
        crate::verify::VerifyCommand::new_box(),
      ],
    }
  }
}
