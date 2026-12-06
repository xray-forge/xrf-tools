use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `dds` domain and the operations it exposes.
pub struct DdsGroup;

impl DdsGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "dds",
      label: "DDS",
      about: "DDS texture file tools",
      commands: vec![
        crate::convert::ConvertCommand::new_box(),
        crate::crop::CropCommand::new_box(),
        crate::info::InfoCommand::new_box(),
        crate::make_bump::MakeBumpCommand::new_box(),
      ],
    }
  }
}
