use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_contract::{RenderLightScales, RenderLighting, RenderViewOptions};
use xrf_renderer_core::ShaderStruct;

use crate::pass::frame_lighting::lighting_frame::LightingFrame;
use crate::pass::frame_lighting::picture_law::PictureLaw;

/// What brings the projected sky to the light's level (`common/sky_level.wgsl`), beside the frame's own lighting.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "SkyLevel")]
pub(crate) struct SkyLevelUniform {
  /// The ambient as the weather authors it, a display value, which the anchored levels stand the sky and the sun over;
  /// then the look's hemisphere scale.
  pub ambient: Vec4,
  /// The exposure the physical levels show the game's pictures at (`PictureLaw`).
  pub picture_law: Vec4,
  /// The share of the fog's colour the sky along the view gives at the anchored levels (`RenderFogColour`).
  pub fog_share: f32,
  /// The world's sky on a level surface, lux, which the physical levels bring the projected sky to; nought elsewhere.
  pub sky_illuminance: f32,
  pub padding: Vec2,
}

impl SkyLevelUniform {
  /// The levels for a view's `options`, the weather's `lighting` and its `frame`.
  pub(crate) fn new(options: &RenderViewOptions, lighting: &RenderLighting, frame: &LightingFrame) -> Self {
    let scales: &RenderLightScales = &options.features.light_scales;

    Self {
      ambient: lighting.get_ambient(scales).extend(scales.hemi),
      picture_law: PictureLaw::of(options, lighting, &frame.exposure).to_vec4(),
      fog_share: options.features.fog.colour.get_sky_share(),
      sky_illuminance: frame.daylight.map_or(0.0, |daylight| daylight.sky),
      padding: Vec2::ZERO,
    }
  }
}
