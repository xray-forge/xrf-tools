use xrf_level_source::LevelConsoleDefaults;
use xrf_renderer_contract::{
  RenderExposureSettings, RenderImageCorrections, RenderLightScales, RenderViewFeatures, RenderViewOptions,
  RenderWaterMode,
};
use xrf_world::WorldToggles;

/// Choices of what a level map shows and of the weather that lights it. The default is the engine's own map at noon,
/// with its water in a flat colour.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelMapLook {
  /// Weather cycle; `None` for the engine's map weather, or the level's own where the game has none.
  pub weather: Option<String>,
  /// Time of day, in seconds since midnight.
  pub time: f32,
  /// Light, exposure and corrections, over those the game ships. Bloom is ignored, since a map has none, and so is the
  /// speed of the adaptation, since a map holds one exposure.
  pub console: LevelConsoleDefaults,
  pub is_watered: bool,
  /// Rendering method of water. The engine's reflects the sky, which leaves it nearly black from above.
  pub water_mode: RenderWaterMode,
  pub is_shadowed: bool,
  /// Whether lamps, campfires and the level's other local lights shine.
  pub is_lit: bool,
  pub is_wallmarked: bool,
  /// Whether each group of the level's spawned objects is drawn.
  pub is_spawned_props: bool,
  pub is_spawned_items: bool,
  pub is_spawned_weapons: bool,
  pub is_spawned_lamps: bool,
}

impl LevelMapLook {
  /// Noon, in seconds since midnight.
  pub const NOON: f32 = 12.0 * 60.0 * 60.0;

  /// Returns the view's options: the renderer's defaults, whatever its user has set, lit and exposed as the look says
  /// and else as the game's `shipped` console does, less what the map leaves out.
  pub(crate) fn to_view_options(&self, shipped: LevelConsoleDefaults) -> RenderViewOptions {
    let mut options: RenderViewOptions = RenderViewOptions::default();

    Self::apply_console(&mut options.features, &self.console.clone().over(shipped));

    options.show.is_wallmarked = self.is_wallmarked;
    options.features.water.is_enabled = self.is_watered;
    options.features.water.mode = self.water_mode;
    options.features.shadows.is_enabled = self.is_shadowed;
    options.features.lights.is_enabled = self.is_lit;

    options
  }

  /// Sets what `console` sets of the light, the exposure and the corrections. Its bloom and the
  /// speed of its adaptation are left out, since a map has neither.
  fn apply_console(features: &mut RenderViewFeatures, console: &LevelConsoleDefaults) {
    let RenderExposureSettings {
      is_enabled,
      amount,
      middle_gray,
      low_luminance,
      ..
    } = features.exposure;

    features.exposure = RenderExposureSettings {
      is_enabled: console.is_tonemapped.unwrap_or(is_enabled),
      amount: console.tonemap_amount.unwrap_or(amount),
      middle_gray: console.tonemap_middle_gray.unwrap_or(middle_gray),
      low_luminance: console.tonemap_low_luminance.unwrap_or(low_luminance),
      ..features.exposure
    };

    let RenderLightScales {
      sun,
      sky_light,
      ambient,
    } = features.light_scales;

    features.light_scales = RenderLightScales {
      sun: console.sun_scale.unwrap_or(sun),
      sky_light: console.hemi_scale.unwrap_or(sky_light),
      ambient: console.ambient_scale.unwrap_or(ambient),
    };

    let RenderImageCorrections {
      exposure,
      gamma,
      saturation,
      grading,
    } = features.corrections;

    features.corrections = RenderImageCorrections {
      exposure: console.image_exposure.unwrap_or(exposure),
      gamma: console.image_gamma.unwrap_or(gamma),
      saturation: console.image_saturation.unwrap_or(saturation),
      grading: console.color_grading.unwrap_or(grading),
    };
  }

  /// Returns what plays in the world: no rain, lightning, wind or ambient effects, and the spawned objects the map
  /// shows. Campfires stay lit, since they light the ground around them.
  pub(crate) fn to_world_toggles(&self) -> WorldToggles {
    WorldToggles {
      is_rainy: false,
      is_thundering: false,
      is_windy: false,
      is_ambient_effect_played: false,
      is_spawned_props: self.is_spawned_props,
      is_spawned_items: self.is_spawned_items,
      is_spawned_weapons: self.is_spawned_weapons,
      is_spawned_lamps: self.is_spawned_lamps,
      ..WorldToggles::default()
    }
  }
}

impl Default for LevelMapLook {
  fn default() -> Self {
    Self {
      weather: None,
      time: Self::NOON,
      console: LevelConsoleDefaults::default(),
      is_watered: true,
      water_mode: RenderWaterMode::FlatColor,
      is_shadowed: true,
      is_lit: true,
      is_wallmarked: true,
      is_spawned_props: false,
      is_spawned_items: false,
      is_spawned_weapons: false,
      is_spawned_lamps: false,
    }
  }
}
