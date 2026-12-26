use xrf_renderer_contract::{RenderExposureSettings, RenderLightLevel};
use xrf_renderer_core::ShaderStruct;

use crate::feature::image::exposure::exposure_step::ExposureStep;
use crate::feature::image::exposure::exposure_uniform::ExposureUniform;
use crate::lighting::srgb::SRGB_DISPLAY_POWER;
use crate::lighting::unit::light_unit::PHYSICAL_LIGHT_UNIT;

/// Uniform of linear lighting's exposure, read by `shaders/frame/exposure_histogram.wgsl`: the histogram's range, the
/// law that sets the scale, its speeds and bounds, and the engine's adaptation used at the authored levels.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "ExposureHistogram")]
pub(crate) struct ExposureHistogramUniform {
  pub least_log: f32,
  pub span_log: f32,
  pub aim: f32,
  pub reference_log: f32,
  pub kept_share: f32,
  /// Lowest log2 luminance the frame's average is shown at, which limits how dark a scene looks.
  pub darkest_log: f32,
  /// Seconds by which the law steps this frame; zero while a flash holds it.
  pub delta: f32,
  pub brightening: f32,
  pub darkening: f32,
  /// Distance from the target, in stops, within which the scale eases in exponentially.
  pub easing_stops: f32,
  pub low_share: f32,
  pub high_share: f32,
  pub least_scale_log: f32,
  pub most_scale_log: f32,
  /// One to take the target scale at once, as on the first metered frame.
  pub snap: f32,
  /// One when the scale is the engine's own, at the authored and anchored levels.
  ///
  /// The frame is then read as the engine's meter reads its high part, with the sky, so a bright sky darkens the ground
  /// as it does in the engine.
  pub is_engine_metered: f32,
  /// Engine's adaptation (`ExposureUniform`): its middle grey, luminance weight, floor, and this frame's step.
  pub engine_target: f32,
  pub engine_weight: f32,
  pub engine_floor: f32,
  pub engine_blend: f32,
  /// Compensation as a factor of the scale, left out of the engine's step.
  pub compensation_scale: f32,
}

impl ExposureHistogramUniform {
  /// Number of bins for the frame's log2 luminance.
  pub(crate) const BINS: u32 = 128;
  /// Slots after the histogram's bins: the engine meter's sum and count.
  pub(crate) const ENGINE_SLOTS: u32 = 2;
  /// Share of the frame below its bright end, which display transforms never show brighter than the engine's curve does
  /// (`DisplayMode::get_lift`).
  #[cfg(test)]
  pub(crate) const BRIGHT_SHARE: f32 = 0.99;
  /// Range of the bins in log2 luminance: from about 1/16 000 cd/m², below starlight, to 65 000, above sunlit snow.
  pub(crate) const LEAST_LOG: f32 = -14.0;
  pub(crate) const MOST_LOG: f32 = 16.0;
  /// Luminance the compensation aims at, middle grey.
  pub(crate) const MIDDLE_GREY: f32 = 0.18;
  /// Log2 luminance of a daylit exterior's average as the level meters it, without the sky, about 510 cd/m².
  pub(crate) const DAYLIT_LOG: f32 = 9.0;
  /// Stops below the aim at which a daylit exterior's average is shown, as the engine's display shows noon.
  pub(crate) const DAYLIT_STOPS: f32 = -1.21;
  /// Share of a scene's distance from a daylit exterior that is kept; the engine's own exposure also adapts only
  /// slightly.
  pub(crate) const KEPT_SHARE: f32 = 0.81;
  /// Change of the law's scale per stop of brighter land, in log2.
  pub(crate) const LAW_SLOPE: f32 = Self::KEPT_SHARE - 1.0;
  /// Lowest level of the darkest scene at the physical levels, in stops below the aim, so a moonlit night stays
  /// readable; the authored levels never reach it.
  pub(crate) const PHYSICAL_DARKEST_STOPS: f32 = 4.0;
  /// Speeds of the scale in stops a second, faster toward a darker image than a brighter one, as the eye adapts.
  ///
  /// A night at the physical levels, eleven stops below noon, settles in about three seconds.
  pub(crate) const DARKENING: f32 = 12.0;
  pub(crate) const BRIGHTENING: f32 = 4.0;
  /// Distance from the target, in stops, within which the scale moves by a share of what is left, so a flicker or short
  /// flash barely moves it.
  ///
  /// Unreal's eye adaptation also becomes exponential at 1.5 stops (`r.EyeAdaptation.ExponentialTransitionDistance`).
  pub(crate) const EASING_STOPS: f32 = 1.5;
  /// Range of the metered light that is averaged, from darkest to brightest, as shares of its total count.
  pub(crate) const LOW_SHARE: f32 = 0.1;
  pub(crate) const HIGH_SHARE: f32 = 0.9;
  /// Bounds of the scale in log2: middle grey shown at about 47 000 cd/m², or at about 1/1 400.
  pub(crate) const LEAST_SCALE_LOG: f32 = -18.0;
  pub(crate) const MOST_SCALE_LOG: f32 = 8.0;

  /// Returns the scale for a daylit exterior, raised by `compensation` stops: linear lighting's first scale, also held
  /// while it does not adapt.
  pub(crate) fn get_daylight_scale(compensation: f32) -> f32 {
    (Self::MIDDLE_GREY.log2() + compensation + Self::DAYLIT_STOPS - Self::DAYLIT_LOG).exp2()
  }

  /// Returns a daylit exterior's average as exposed by `scale`, the display transforms' key when nothing is metered.
  ///
  /// At `get_daylight_scale` it is `DAYLIT_STOPS` from middle grey, raised by the compensation.
  pub(crate) fn get_daylit_key(scale: f32) -> f32 {
    scale * Self::DAYLIT_LOG.exp2()
  }

  /// Returns the log2 scale the law gives a frame whose land averages 1 cd/m², raised by `compensation`; each brighter
  /// stop changes it by `LAW_SLOPE`.
  ///
  /// It follows `cs_settle` without the limit on the dark: a daylit exterior lands at `DAYLIT_STOPS`, and other frames
  /// keep `KEPT_SHARE` of their distance from it, within the scale's bounds.
  pub(crate) fn get_law_offset(compensation: f32) -> f32 {
    Self::MIDDLE_GREY.log2() + compensation + Self::DAYLIT_STOPS - Self::KEPT_SHARE * Self::DAYLIT_LOG
  }

  /// Returns the scale the law gives a frame whose `land` has this log2 average at a scale of one (`get_law_offset`).
  #[cfg(test)]
  pub(crate) fn get_law_scale(compensation: f32, land: f32) -> f32 {
    (Self::get_law_offset(compensation) + Self::LAW_SLOPE * land)
      .clamp(Self::LEAST_SCALE_LOG, Self::MOST_SCALE_LOG)
      .exp2()
  }

  /// Returns the authored levels' scale for the engine's scale `engine`, raised by `compensation`.
  ///
  /// The authored frame holds the engine's display values decoded at the light's unit, so the scale is raised to the
  /// display's power and divided by the unit; `engine_scale` in `frame/exposure_histogram` inverts this. The unit is
  /// the authored levels' weather unit (`LightUnits::of`).
  pub(crate) fn get_engine_scale(engine: f32, compensation: f32) -> f32 {
    engine.powf(SRGB_DISPLAY_POWER) * compensation.exp2() / PHYSICAL_LIGHT_UNIT
  }

  /// Returns the scale held at the light's `level` without adaptation, raised by `compensation`: one, the engine's, at
  /// the authored and anchored levels, or a daylit exterior's at the physical levels.
  pub(crate) fn get_held_scale(level: RenderLightLevel, compensation: f32) -> f32 {
    match level {
      RenderLightLevel::Authored | RenderLightLevel::Anchored => Self::get_engine_scale(1.0, compensation),
      RenderLightLevel::Physical => Self::get_daylight_scale(compensation),
    }
  }

  /// Creates the metering of a frame at the light's `level`, advanced by `step`.
  ///
  /// The authored and anchored levels use the engine's adaptation, moved by its blend.
  pub(crate) fn new(settings: &RenderExposureSettings, level: RenderLightLevel, step: ExposureStep) -> Self {
    let aim: f32 = Self::MIDDLE_GREY.log2() + settings.compensation;
    let engine: ExposureUniform = ExposureUniform::new(settings, step.engine_blend);

    Self {
      least_log: Self::LEAST_LOG,
      span_log: Self::MOST_LOG - Self::LEAST_LOG,
      aim: (aim + Self::DAYLIT_STOPS).exp2(),
      reference_log: Self::DAYLIT_LOG,
      kept_share: Self::KEPT_SHARE,
      darkest_log: match level {
        RenderLightLevel::Authored | RenderLightLevel::Anchored => Self::LEAST_LOG,
        RenderLightLevel::Physical => aim - Self::PHYSICAL_DARKEST_STOPS,
      },
      delta: if step.is_held { 0.0 } else { step.delta },
      brightening: Self::BRIGHTENING,
      darkening: Self::DARKENING,
      easing_stops: Self::EASING_STOPS,
      low_share: Self::LOW_SHARE,
      high_share: Self::HIGH_SHARE,
      least_scale_log: Self::LEAST_SCALE_LOG,
      most_scale_log: Self::MOST_SCALE_LOG,
      snap: f32::from(u8::from(step.is_snapped)),
      is_engine_metered: f32::from(u8::from(level != RenderLightLevel::Physical)),
      engine_target: engine.target_gray,
      engine_weight: engine.weight,
      engine_floor: engine.floor_luminance,
      engine_blend: engine.blend,
      compensation_scale: settings.compensation.exp2(),
    }
  }
}
