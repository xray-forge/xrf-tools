use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `object` domain, the SDK's editable objects, and the operations it exposes.
pub struct ObjectGroup;

impl ObjectGroup {
  /// The group, as dispatch and `docs generate` register it.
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
