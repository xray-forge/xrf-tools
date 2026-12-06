use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `ogf` domain and the operations it exposes.
pub struct OgfGroup;

impl OgfGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "ogf",
      label: "OGF",
      about: "OGF model tools",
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
