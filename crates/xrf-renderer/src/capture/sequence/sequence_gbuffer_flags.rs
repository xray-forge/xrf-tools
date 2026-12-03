/// A sequence frame's G-buffer flags: each texel's byte of the flags the material target holds in its alpha
/// (`shaders/common/gbuffer_flags.wgsl`), rows top to bottom at the size the scene was drawn at, which a temporal
/// upscale draws smaller than the frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SequenceGbufferFlags {
  pub width: u32,
  pub height: u32,
  pub flags: Vec<u8>,
}

impl SequenceGbufferFlags {
  /// What is a plant: grass, a swaying tree's leaves however lit and moved, and the impostors standing for trees.
  pub const PLANT: u8 = 8;
  /// What moved by itself since the last frame, swayed by the wind.
  pub const MOVED: u8 = 2;
  /// What is grass.
  pub const GRASS: u8 = 1;
}
