use xrf_renderer_contract::RenderGrassSettings;

use crate::feature::scene::grass::cards::grass_cards::GrassCards;

/// How the contact shadows' march takes grass as a caster: nothing by default, as grass casting none is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ContactGrass {
  /// Metres from the eye grass hides a ray to.
  pub reach: f32,
  /// Metres from the eye it fades out from.
  pub fade_from: f32,
  /// The share of a light it hides (`RenderGrassSettings::get_shadow_strength`).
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
