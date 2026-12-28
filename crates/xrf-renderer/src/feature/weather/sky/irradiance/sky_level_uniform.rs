use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_contract::{RenderLightScales, RenderLighting, RenderViewOptions};
use xrf_renderer_core::ShaderStruct;

use crate::pass::frame_lighting::lighting_frame::LightingFrame;
use crate::pass::frame_lighting::picture_law::PictureLaw;

/// Levels that scale the projected sky to the light (`common/sky_level.wgsl`), besides the frame's lighting.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "SkyLevel")]
pub(crate) struct SkyLevelUniform {
  /// The weather's ambient as authored, a display value on which the anchored levels base the sky and the sun, then the
  /// hemisphere scale of the look.
  pub ambient: Vec4,
  /// Exposure at which the physical levels show the game's pictures (`PictureLaw`).
  pub picture_law: Vec4,
  /// Share of the fog's colour taken from the sky along the view at the anchored levels
  /// (`RenderFogSettings::sky_color`).
  pub fog_share: f32,
  /// Illuminance of the real sky on a level surface, in lux, which the physical levels scale the projected sky to; zero
  /// at other levels.
  pub sky_illuminance: f32,
  pub padding: Vec2,
}

impl SkyLevelUniform {
  /// Creates the levels from a view's `options`, the weather's `lighting` and its `frame`.
  pub(crate) fn new(options: &RenderViewOptions, lighting: &RenderLighting, frame: &LightingFrame) -> Self {
    let scales: &RenderLightScales = &options.features.light_scales;

    Self {
      ambient: lighting.get_ambient(scales).extend(scales.hemi),
      picture_law: PictureLaw::of(options, lighting, &frame.exposure).to_vec4(),
      fog_share: options.features.fog.sky_color,
      sky_illuminance: frame.daylight.map_or(0.0, |daylight| daylight.sky),
      padding: Vec2::ZERO,
    }
  }
}
