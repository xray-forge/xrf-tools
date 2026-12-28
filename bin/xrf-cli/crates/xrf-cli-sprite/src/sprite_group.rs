use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `sprite` domain.
pub struct SpriteGroup;

impl SpriteGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "sprite",
      label: "Sprite",
      about: "Pack, unpack and check icon sheets",
      category: Some(CommandCategory::Assets),
      commands: vec![
        crate::pack_description::PackDescriptionCommand::new_box(),
        crate::pack_equipment::PackEquipmentCommand::new_box(),
        crate::unpack_description::UnpackDescriptionCommand::new_box(),
        crate::unpack_equipment::UnpackEquipmentCommand::new_box(),
        crate::verify_equipment::VerifyEquipmentCommand::new_box(),
      ],
    }
  }
}
