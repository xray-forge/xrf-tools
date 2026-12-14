use xrf_level_source::LevelTextureReference;
use xrf_material::XraySurfaceDraw;

/// View-facing thunderbolt glow (`SThunderboltDesc::SFlare`) at the bolt's top or middle.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelThunderboltGradient {
  /// Opacity, multiplied by the strike phase.
  pub opacity: f32,
  /// Horizontal and vertical radius as fractions of the bolt length.
  pub radius: [f32; 2],
  pub texture: LevelTextureReference,
  pub draw: XraySurfaceDraw,
}
