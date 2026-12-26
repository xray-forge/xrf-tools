use xrf_renderer_contract::RenderAmbientOcclusionSettings;
use xrf_renderer_core::ShaderStruct;

use crate::feature::lighting::bitmask::vbao::vbao_frame::VbaoFrame;
use crate::feature::lighting::bitmask::vbao::vbao_light::VbaoLight;
use crate::pass::view::noise_turn::NoiseTurn;

/// Exponent of the filtered visibility at a strength of one, tuned by eye so creases read without blackening.
const BASE_POWER: f32 = 1.5;

/// Longest slice search, as a share of the search target's height.
const MAX_REACH: f32 = 0.2;

/// Frames before the noise repeats.
const NOISE_FRAMES: u32 = 256;

/// Settings of VBAO's search, accumulation and filter, as `shaders/frame/vbao.wgsl` takes them.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Vbao")]
pub(crate) struct VbaoUniform {
  pub radius: f32,
  pub thickness: f32,
  /// Exponent of the filtered visibility.
  pub power: f32,
  /// Metres one pixel of the search target spans one metre from the camera.
  pub spread: f32,
  /// Longest slice search, in pixels of the search target.
  pub reach: f32,
  /// Most frames a pixel is averaged over; one for no averaging.
  pub frames: f32,
  /// One when the last frame's history is valid, else zero.
  pub has_history: f32,
  /// This frame's turn of the slices' noise, from zero to one.
  pub slice_noise: f32,
  /// This frame's shift of the steps' noise, from zero to one.
  pub step_noise: f32,
  /// Scale of the filtered indirect light; zero when none is gathered.
  pub intensity: f32,
  /// One when the last frame's indirect light is valid, else zero.
  pub has_light_history: f32,
  /// Radius the indirect light is gathered from, in metres, at least the occlusion's radius.
  pub light_radius: f32,
  /// Slices about a pixel and steps along each, a lit search's steps past the occlusion's radius, and RTAO's rays per
  /// point.
  pub slices: u32,
  pub steps: u32,
  pub light_steps: u32,
  pub rays: u32,
}

impl VbaoUniform {
  /// Creates the settings for one `frame` of the search, gathering `light` beside the occlusion.
  pub(crate) fn new(settings: &RenderAmbientOcclusionSettings, light: VbaoLight, frame: VbaoFrame) -> Self {
    let frames: u32 = settings.vbao.accumulation;
    let (width, height): (u32, u32) = frame.size;
    let has_history: bool = frame.has_history && frames > 1;
    // Without accumulation the noise holds still, so it never crawls.
    let [slice_noise, step_noise] = NoiseTurn::get_r2(if frames > 1 { frame.frame } else { 0 }, NOISE_FRAMES);

    Self {
      radius: settings.radius,
      thickness: settings.vbao.thickness,
      power: BASE_POWER * settings.strength,
      // The projection's first element is clip x over view x at one metre.
      spread: 2.0 / (frame.projection.x_axis.x * width.max(1) as f32),
      reach: (height as f32 * MAX_REACH).max(1.0),
      frames: frames as f32,
      has_history: f32::from(u8::from(has_history)),
      slice_noise,
      step_noise,
      intensity: light.intensity,
      has_light_history: f32::from(u8::from(frame.has_light_history && has_history)),
      light_radius: light.radius.max(settings.radius),
      slices: settings.vbao.slices,
      steps: settings.vbao.steps,
      light_steps: light.steps,
      rays: settings.rtao.rays,
    }
  }
}
