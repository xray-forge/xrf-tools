use xrf_math::glam::Vec4;
use xrf_renderer_contract::{RenderLighting, RenderViewOptions};

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::exposure::histogram::exposure_histogram_uniform::ExposureHistogramUniform;
use crate::lighting::unit::light_unit::PHYSICAL_LIGHT_UNIT;
use crate::lighting::unit::light_units::LightUnits;

/// Exposure of the game's pictures (sky, clouds, fog colour) at the physical light levels: log2 per engine light unit,
/// as a clamped line over the log2 of the weather's unit (`LightUnits::weather`). The GPU evaluates it once it has
/// projected the sky (`lighting_in_unit` in `common/sky_level.wgsl`).
///
/// The game paints its sky and fog relative to the authored ground. The physical levels brighten a night's land by many
/// stops, which would show banding in an eight-bit night sky, so the pictures take the exposure the authored law gives
/// the same land in the authored units. The display transform is inverted where the sky enters the scene
/// (`picture_for_display` in `common/display_transform`), so the exposure is the same under every display.
///
/// The result is taken against the pre-exposure read back with its metering (`LightingUniform::pictures`), so an
/// exposure that snaps ahead of its readback, on a first frame or a cut, does not change the sky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PictureLaw {
  pub offset: f32,
  pub slope: f32,
  pub least: f32,
  pub most: f32,
}

impl PictureLaw {
  /// Bound for an exposure the law does not limit, near the range of a float.
  const UNBOUNDED: f32 = f32::MAX_EXP as f32 - 2.0;

  /// Creates the law from a view's options, weather and metered exposure; before any land is metered, the pictures take
  /// the whole pre-exposure.
  pub(crate) fn of(options: &RenderViewOptions, lighting: &RenderLighting, exposure: &ExposureDecisions) -> Self {
    let Some(land) = exposure.metering.land else {
      return Self {
        offset: exposure.pre_exposure.current.max(f32::MIN_POSITIVE).log2(),
        slope: 1.0,
        least: -Self::UNBOUNDED,
        most: Self::UNBOUNDED,
      };
    };
    // The land as the authored levels would light it, with their unit and key light gain.
    let gain: f32 = LightUnits::get_key_gain(lighting.get_sun_color(&options.features.light_scales));
    let unit: f32 = PHYSICAL_LIGHT_UNIT.log2();
    let slope: f32 = ExposureHistogramUniform::LAW_SLOPE;

    Self {
      offset: unit
        + ExposureHistogramUniform::get_law_offset(options.features.exposure.compensation)
        + slope * (land + unit + gain.log2()),
      slope: -slope,
      least: unit + ExposureHistogramUniform::LEAST_SCALE_LOG,
      most: unit + ExposureHistogramUniform::MOST_SCALE_LOG,
    }
  }

  /// Packs the law as `SkyLevelUniform::picture_law` holds it.
  pub(crate) fn to_vec4(self) -> Vec4 {
    Vec4::new(self.offset, self.slope, self.least, self.most)
  }
}
