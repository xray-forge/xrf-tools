use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `xray-ogf` domain.
pub struct OgfGroup;

impl OgfGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "xray-ogf",
      label: "X-Ray OGF",
      about: "Inspect, check, repair and patch OGF models",
      category: Some(CommandCategory::Assets),
      commands: vec![
        crate::fix::FixCommand::new_box(),
        crate::info::InfoCommand::new_box(),
        crate::patch_motion_refs::PatchMotionRefsCommand::new_box(),
        crate::patch_texture_refs::PatchTextureRefsCommand::new_box(),
        crate::verify::VerifyCommand::new_box(),
      ],
    }
  }
}
