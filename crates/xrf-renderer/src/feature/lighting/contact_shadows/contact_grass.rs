use xrf_renderer_contract::RenderGrassSettings;

use crate::feature::scene::grass::cards::grass_cards::GrassCards;

/// Grass as a caster of the contact shadows' march; the default casts nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ContactGrass {
  /// Metres from the eye within which grass blocks a ray.
  pub reach: f32,
  /// Metres from the eye where grass starts to fade out.
  pub fade_from: f32,
  /// Share of a light the grass hides (`RenderGrassSettings::get_shadow_strength`).
  pub strength: f32,
}

impl ContactGrass {
  pub(crate) fn new(settings: &RenderGrassSettings) -> Self {
    if !settings.is_enabled || !settings.is_casting() {
      return Self::default();
    }

    let (reach, fade): (f32, f32) = GrassCards::get_reach(settings, None);

    Self {
      reach,
      fade_from: reach - fade,
      strength: settings.get_shadow_strength(),
    }
  }
}
