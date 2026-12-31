use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `sound` domain, sounds with their settings in definition files.
pub struct SoundGroup;

impl SoundGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "sound",
      label: "Sound",
      about: "Import X-Ray sounds, and check sounds against the .ltx files with their distances and volume",
      category: Some(CommandCategory::Assets),
      commands: vec![
        crate::import_xray::ImportXrayCommand::new_box(),
        crate::verify::VerifyCommand::new_box(),
      ],
    }
  }
}
