/// Unlit drawing of a surface that fades by its angle to the eye, as a Fresnel term does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaterialFade {
  /// Whether the surface is strongest where it faces the eye, instead of at its rim.
  pub is_facing: bool,
  /// Whether it is a grey of its faded alpha, instead of its colour.
  pub is_alpha_only: bool,
}
