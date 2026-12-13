use serde::{Deserialize, Serialize};

/// What of a scene a view shows, each feeding which passes its frame graph declares: the sky and what crosses it, the
/// fog, the sun's flares and shafts, the wall marks, the particles, and the surfaces that cut out or blend.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderShowFlags {
  /// Whether the weather's sky is drawn behind the level, rather than a plain backdrop.
  pub is_sky_visible: bool,
  /// Whether the weather's clouds cross the sky.
  pub is_clouded: bool,
  /// Whether the distance fades into the sky's haze rather than into the sky itself.
  pub is_sky_hazed: bool,
  /// Whether the weather's fog hides the distance.
  pub is_fogged: bool,
  /// Whether the sun's lens flares are drawn over the frame, `disable_lens_flare 0`; its sprite and gradient are drawn
  /// either way.
  pub is_lens_flared: bool,
  /// Whether the sun's light shafts are drawn through its shadow, `r2_sun_shafts` (`r2_sunshafts_mode volumetric` on
  /// Monolith) at its highest quality.
  pub is_sun_shafted: bool,
  /// Whether the level's wall marks are laid over its surfaces.
  pub is_wallmarked: bool,
  /// Whether the level's particle systems play and draw.
  pub is_particled: bool,
  /// Whether surfaces cut out and blend as their shaders ask, or draw solid.
  pub is_alpha_visible: bool,
  /// Whether calibration props stand ahead of where the camera stood when they were first shown: a grey sphere of a
  /// grey card's albedo, a white one, a metal mirror and a colour chart, lit as the level's surfaces are.
  pub is_calibration_visible: bool,
  /// Whether a level is drawn while it opens, before it first stands ready. On, as an editor wants, the level is drawn
  /// as it streams in. Off, as a game under its loading view wants, the viewport draws its page alone until the level
  /// is ready, and its first frame of the level is a cut. A level that has not stood ready 30 s after its scene was
  /// made is drawn either way.
  pub is_opening_drawn: bool,
}

impl Default for RenderShowFlags {
  fn default() -> Self {
    Self {
      is_sky_visible: true,
      is_clouded: true,
      is_sky_hazed: false,
      is_fogged: true,
      is_lens_flared: true,
      is_sun_shafted: true,
      is_wallmarked: true,
      is_particled: true,
      is_alpha_visible: true,
      is_calibration_visible: false,
      is_opening_drawn: true,
    }
  }
}

impl RenderShowFlags {
  /// Whether a level is drawn this frame. `is_opening` says whether the level has yet to first stand ready.
  pub fn is_level_drawn(&self, is_opening: bool) -> bool {
    self.is_opening_drawn || !is_opening
  }
}
