use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `dds` domain.
pub struct DdsGroup;

impl DdsGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "dds",
      label: "DDS",
      about: "Inspect, convert and crop DDS textures, and create bump maps",
      category: Some(CommandCategory::Assets),
      commands: vec![
        crate::convert::ConvertCommand::new_box(),
        crate::crop::CropCommand::new_box(),
        crate::info::InfoCommand::new_box(),
        crate::make_bump::MakeBumpCommand::new_box(),
      ],
    }
  }
}
