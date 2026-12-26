/// G-buffer flags of a sequence frame, a byte per texel from the material target's alpha
/// (`shaders/common/gbuffer_flags.wgsl`).
///
/// Rows run top to bottom at the scene's drawn size, which is smaller than the frame under temporal upscaling.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SequenceGBufferFlags {
  pub width: u32,
  pub height: u32,
  pub flags: Vec<u8>,
}

impl SequenceGBufferFlags {
  /// Flag of plants: grass, tree leaves and tree impostors.
  pub const PLANT: u8 = 8;
  /// Flag of texels that moved on their own since the last frame, swayed by the wind.
  pub const MOVED: u8 = 2;
  /// Flag of grass.
  pub const GRASS: u8 = 1;
}
