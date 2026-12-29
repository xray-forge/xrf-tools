use xrf_renderer_contract::RenderReflectionSettings;
use xrf_renderer_core::ShaderStruct;

use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;
use crate::feature::tracing::reflections::trace::reflection_trace_frame::ReflectionTraceFrame;
use crate::pass::view::noise_turn::NoiseTurn;

/// Uniform of the reflections' trace and filters (`shaders/frame/reflections.wgsl`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Reflections")]
pub(crate) struct ReflectionUniform {
  /// Most cells of the depth pyramid a ray crosses.
  pub crossings: u32,
  /// Frame count, which varies the pixels that trace and the texels they stand for.
  pub frame: u32,
  /// Scale of the share of a surface's reflection that a traced one replaces, and of a puddle coat's reflectance.
  pub intensity: f32,
  /// Longest trace of a ray, in metres.
  pub distance: f32,
  /// One when the last frame's reflections are available.
  pub has_history: f32,
  /// Frame pixels per traced pixel, each way.
  pub ratio: f32,
  /// One when the last frame's scene and depth are available for a hit's colour.
  pub has_source: f32,
  /// One when a ray the screen does not answer is traced against the level's geometry: asked for, on a device that can.
  pub is_traced: f32,
  /// Frames such a pixel waits between its rays, with the last answer reprojected in between.
  pub trace_interleave: u32,
  /// Specular share below which a pixel is not traced.
  pub trace_floor: f32,
  /// Offset of each pixel's noise this frame, each way.
  pub noise_x: f32,
  pub noise_y: f32,
}

impl ReflectionUniform {
  /// Values of `trace_floor`. The first traces a dielectric's 4%, and a film of water's 2% but where it is seen near head
  /// on. The second, for a dry level unless the settings trace dry surfaces, traces only metal and glass-like surfaces
  /// and leaves the rest to the prefiltered sky.
  pub(crate) const TRACE_FLOOR: f32 = 0.02;
  pub(crate) const DRY_TRACE_FLOOR: f32 = 0.08;

  /// Creates the uniform from the `settings`, how they are traced and the `frame`. A raw trace has every pixel trace
  /// every frame.
  pub(crate) fn new(settings: &RenderReflectionSettings, trace: ReflectionTrace, frame: ReflectionTraceFrame) -> Self {
    let [noise_x, noise_y] = NoiseTurn::get_r2(frame.frame, NoiseTurn::FRAMES);

    Self {
      crossings: settings.steps,
      frame: frame.frame,
      intensity: settings.intensity,
      distance: settings.distance,
      has_history: f32::from(u8::from(frame.has_history)),
      ratio: trace.get_ratio() as f32,
      has_source: f32::from(u8::from(frame.has_source)),
      is_traced: f32::from(u8::from(settings.is_traced && frame.can_trace)),
      trace_interleave: if trace.is_raw { 1 } else { settings.trace_interval },
      trace_floor: if settings.is_dry_traced || frame.is_wet {
        Self::TRACE_FLOOR
      } else {
        Self::DRY_TRACE_FLOOR
      },
      noise_x,
      noise_y,
    }
  }
}
