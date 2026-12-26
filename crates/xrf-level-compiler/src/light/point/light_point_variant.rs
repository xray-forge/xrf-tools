use crate::ray::ray_rules::RayRules;

/// Compiler whose `LightPoint` to follow; the copies differ in a static point light's fading and in their ray rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LightPointVariant {
  /// xrDO_Light (`xrDO_Light/LightThread.cpp`): a static point light is divided by its attenuation, with rays by
  /// `RayRules::DETAILS`.
  Details,
  /// xrLC (`xrLC_Light/xrDeflectorLight.cpp`), with rays by `RayRules::LEVEL`.
  ///
  /// A static point light is multiplied by its attenuation's inverse less its falloff at that distance, so it ends at
  /// its range.
  Level,
}

impl LightPointVariant {
  /// Returns the rules of the shadow rays.
  pub(crate) fn get_rules(self) -> RayRules {
    match self {
      Self::Details => RayRules::DETAILS,
      Self::Level => RayRules::LEVEL,
    }
  }
}
