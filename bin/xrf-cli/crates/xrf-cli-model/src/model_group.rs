use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `model` domain, glTF models.
pub struct ModelGroup;

impl ModelGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "model",
      label: "Model",
      about: "Turn X-Ray models and motions into glTF files, and print and check glTF models",
      category: Some(CommandCategory::Assets),
      commands: vec![
        crate::import_xray::ImportXrayCommand::new_box(),
        crate::info::InfoCommand::new_box(),
        crate::verify::VerifyCommand::new_box(),
        crate::link_textures::LinkTexturesCommand::new_box(),
      ],
    }
  }
}
