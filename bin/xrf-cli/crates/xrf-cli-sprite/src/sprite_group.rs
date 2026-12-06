use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `sprite` domain and the operations it exposes.
pub struct SpriteGroup;

impl SpriteGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "sprite",
      label: "Sprite",
      about: "Sprite sheet tools",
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
