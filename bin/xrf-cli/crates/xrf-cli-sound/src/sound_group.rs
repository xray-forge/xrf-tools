use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `sound` domain, sounds with their settings in definition files.
pub struct SoundGroup;

impl SoundGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "sound",
      label: "Sound",
      about: "Turn X-Ray sounds into sounds whose distances and volume are in .ltx files",
      category: Some(CommandCategory::Assets),
      commands: vec![crate::import_xray::ImportXrayCommand::new_box()],
    }
  }
}
