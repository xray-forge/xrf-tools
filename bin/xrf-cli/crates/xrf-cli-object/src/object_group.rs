use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// Command group of the `object` domain, the SDK's editable objects.
pub struct ObjectGroup;

impl ObjectGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "object",
      label: "Object",
      about: "SDK editable object (.object) tools",
      commands: vec![
        crate::compile::CompileCommand::new_box(),
        crate::decompile::DecompileCommand::new_box(),
        crate::verify::VerifyCommand::new_box(),
      ],
    }
  }
}
