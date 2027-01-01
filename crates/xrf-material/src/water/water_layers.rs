/// Layers of a water's colour over its base.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WaterLayers {
  /// Whether the sky shows in it.
  pub is_reflecting: bool,
  /// Whether the sun leaves a highlight on it.
  pub is_specular: bool,
  /// Whether its base is lit once more, which darkens it as clear water is.
  pub is_transparent: bool,
  /// Whether it foams in the shallows.
  pub is_foamed: bool,
}
