/// Textures that hold the pictures of impostors.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StaticSectorImpostorSurface {
  /// Number of the surface in the level, by which sectors share it and its flat colour is chosen.
  pub id: u16,
  /// Colour and opacity; drawn in the flat colour without it.
  pub base_texture: Option<String>,
  /// Normal in the picture's axes with `z` into the picture, and the share of the sky's light in its alpha.
  pub normal_texture: Option<String>,
}
