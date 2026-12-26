use crate::feature::scene::drawable::drawable_kind::DrawableKind;

/// Shadow casters of a drawable kind in the local lights' faces, for a light near the eye that reaches them. Their sway
/// redraws a face as the trees' does.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LightCasters {
  pub kind: DrawableKind,
  /// Farthest they stand from the eye, in metres.
  pub reach: f32,
  /// Farthest a light that draws them stands from the eye, in metres.
  pub light_distance: f32,
  /// Greatest lean in the wind in metres, by which a face over them is redrawn as for a tree.
  pub lean: f32,
  /// Share of the light they block.
  pub strength: f32,
}
