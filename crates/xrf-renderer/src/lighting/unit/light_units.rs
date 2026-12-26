use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLightLevel, RenderLighting, RenderViewOptions, luminance};

use crate::lighting::srgb::{authored_colour, authored_light};
use crate::lighting::unit::light_unit::PHYSICAL_LIGHT_UNIT;

/// Units of a view's light: the cd/m² of a light of one in the engine's units, for the weather and for the local
/// lights, and the gain on the lights.
///
/// - Engine lighting: one for all three.
/// - Authored levels: the unit of linear lighting for both, with the gain of the key light.
/// - Anchored levels: the same unit without a gain, as each light is decoded where it is anchored (`anchored_light`).
/// - Physical levels: real lamps for the local lights.
///
/// At the physical levels the GPU sets the weather's unit, so that its sky lights a level surface as the real sky does
/// (`physical_sky` in `common/sky_level.wgsl`). The value here applies while the sky gives no light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LightUnits {
  /// Unit of the sky, the clouds, the hemisphere, the ambient and the fog, and of the sun at the authored levels.
  pub weather: f32,
  /// Unit of the lamps and the self-lit surfaces.
  pub local: f32,
  /// Gain on the lights besides their unit: the key light's at the authored levels, else one.
  ///
  /// It applies to the weather's sun, ambient and hemisphere and to the lamps, whose strength `authored_light` keeps.
  /// Pictures (the sky, the clouds, the fog, the self-lit surfaces) are decoded as shown and take no gain.
  pub light_gain: f32,
}

impl LightUnits {
  /// Units of the engine's lighting, whose values have none.
  pub(crate) const NONE: Self = Self {
    weather: 1.0,
    local: 1.0,
    light_gain: 1.0,
  };
  /// Share of the unit for the local lights at the physical levels. It brings an engine lamp's 130 000 to 500 000 cd,
  /// from its range (`LIGHT_ENERGY_SHARE`), to a real lamp's 130 to 500.
  pub(crate) const PHYSICAL_LOCAL: f32 = 1e-3;
  /// Least gain of the weather's key light: the slope of the sRGB encoding at black. A lower gain would darken the
  /// night's fill along with a fading key light.
  pub(crate) const LEAST_KEY_GAIN: f32 = 1.0 / 12.92;

  /// Returns the units of a view's light under `lighting`.
  pub(crate) fn of(options: &RenderViewOptions, lighting: &RenderLighting) -> Self {
    if !options.is_light_linear() {
      return Self::NONE;
    }

    let (local, light_gain): (f32, f32) = match options.features.light_level {
      RenderLightLevel::Physical => (PHYSICAL_LIGHT_UNIT * Self::PHYSICAL_LOCAL, 1.0),
      RenderLightLevel::Anchored => (PHYSICAL_LIGHT_UNIT, 1.0),
      RenderLightLevel::Authored => (
        PHYSICAL_LIGHT_UNIT,
        Self::get_key_gain(lighting.get_sun_color(&options.features.light_scales)),
      ),
    };

    Self {
      weather: PHYSICAL_LIGHT_UNIT,
      local,
      light_gain,
    }
  }

  /// Returns the gain of the lights at the authored levels: the decoded luminance of the key light (the weather's sun,
  /// or its moon by night) over its kept luminance.
  ///
  /// The lights keep their strengths relative to each other, as the game balances them (`authored_light`), while the
  /// range of the day follows the decode of the key light, as on the engine's display. A moon 20 times dimmer than the
  /// sun in display values is then shown hundreds of times darker. The gain is at least `LEAST_KEY_GAIN`, which covers
  /// the dark key between the last keyframe of the sun and the first of the moon.
  pub(crate) fn get_key_gain(key: Vec3) -> f32 {
    let kept: f32 = luminance(authored_light(key, true));

    if kept <= 0.0 {
      return Self::LEAST_KEY_GAIN;
    }

    (luminance(authored_colour(key, true)) / kept).max(Self::LEAST_KEY_GAIN)
  }
}
