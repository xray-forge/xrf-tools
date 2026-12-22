use xrf_math::glam::Vec4;
use xrf_renderer_contract::{RenderLighting, RenderViewOptions};

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::exposure::histogram::exposure_histogram_uniform::ExposureHistogramUniform;
use crate::lighting::unit::light_unit::PHYSICAL_LIGHT_UNIT;
use crate::lighting::unit::light_units::LightUnits;

/// The exposure the physical light levels show the game's pictures (the sky, the clouds, the fog's colour) at, log2 per
/// light of one in the engine's units, as a line over the weather's own unit (`LightUnits::weather`, log2), which the
/// GPU settles from the sky it projects (`lighting_in_unit` in `common/sky_level.wgsl`), held within bounds.
///
/// The game paints its sky and fog at their own levels against the ground's. The authored levels' exposure shows them
/// as the engine's display does, the whole of it. The physical levels lift a night's land towards being readable, many
/// stops past the authored law, which would blow a sky's eight-bit night picture out into its steps: the pictures are
/// shown at the exposure the authored law gives the frame's land in the authored levels' units instead. A transform's
/// own lift and look are undone where the sky enters the scene (`picture_for_display` in `common/display_transform`),
/// so the exposure is the same under every display.
///
/// It is set against the scale the frame's light is written at, the pre-exposure read back with the metering it comes
/// from (`LightingUniform::pictures`), so a frame's exposure snapping ahead of its read-back copy (the first frame, a
/// cut) cannot carry the sky with it for the frames until the copy is back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PictureLaw {
  pub offset: f32,
  pub slope: f32,
  pub least: f32,
  pub most: f32,
}

impl PictureLaw {
  /// The bounds of an exposure the law does not set: a float's own.
  const UNBOUNDED: f32 = f32::MAX_EXP as f32 - 2.0;

  /// The law for a view's `options`, the weather's `lighting` and what its `exposure` metered: before it metered any
  /// land, the whole of the pre-exposure.
  pub(crate) fn of(options: &RenderViewOptions, lighting: &RenderLighting, exposure: &ExposureDecisions) -> Self {
    let Some(land) = exposure.metering.land else {
      return Self {
        offset: exposure.pre_exposure.current.max(f32::MIN_POSITIVE).log2(),
        slope: 1.0,
        least: -Self::UNBOUNDED,
        most: Self::UNBOUNDED,
      };
    };
    // The land as the authored levels would light it: their unit, their key light's gain, in place of the world's.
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

  /// As `SkyLevelUniform::picture_law` holds it.
  pub(crate) fn to_vec4(self) -> Vec4 {
    Vec4::new(self.offset, self.slope, self.least, self.most)
  }
}
