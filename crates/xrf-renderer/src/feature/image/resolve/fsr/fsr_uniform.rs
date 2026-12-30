use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_contract::CameraView;
use xrf_renderer_core::ShaderStruct;

use crate::feature::image::resolve::fsr::fsr_dispatch::FsrDispatch;
use crate::pass::view::first_person_lens::FirstPersonLens;

/// Uniform `cbFSR3Upscaler`, laid out as `Fsr` in `shaders/frame/fsr/common.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Fsr")]
pub(crate) struct FsrUniform {
  pub render_size: Vec2,
  pub display_size: Vec2,
  /// Jitter with FSR's sign, the opposite of the renderer's: the sample of drawn texel `m` is at `m + 0.5 - jitter`.
  pub jitter: Vec2,
  pub previous_jitter: Vec2,
  pub downscale: Vec2,
  /// Size of the shading change, half the drawn size: `ShadingChangeRenderSize`.
  pub shading_size: Vec2,
  /// Terms from device depth to view depth, `y / (d - x)`, and the inverse scales of the projection:
  /// `fDeviceToViewDepth`.
  pub device_to_view: Vec4,
  pub jitter_phase_count: f32,
  /// Frames since the last reset, zero on the first.
  pub frame_index: f32,
  /// Reduction of the history's weight by motion: `fVelocityFactor`.
  pub velocity_factor: f32,
  /// One when the colour is linear light beyond the display's range: `FFX_FSR3UPSCALER_OPTION_HDR_COLOR_INPUT`.
  pub hdr: f32,
  /// This frame's pre-exposure over the last's, by which the last frame's colour and lumas are multiplied:
  /// `fDeltaPreExposure`.
  pub delta_pre_exposure: f32,
  /// Device depth past which a surface is a first-person place; one, which none passes, without a lens for them.
  pub first_person_depth: f32,
  pub _pad: [f32; 2],
  /// Row that takes a place in this frame's view space to its depth in the last frame's, in metres.
  pub previous_view_depth: Vec4,
}

impl FsrUniform {
  /// AMD's default `fVelocityFactor`, at which the history's weight reaches its minimum at half a 4K pixel of motion.
  pub(crate) const VELOCITY_FACTOR: f32 = 1.0;

  /// Creates the constants of a `dispatch` through `view`'s lens; its jitter has `y` down.
  pub(crate) fn new(dispatch: FsrDispatch, view: &CameraView) -> Self {
    let (near, far): (f32, f32) = view.get_depth_range();
    let shading: (u32, u32) = Self::get_shading_size(dispatch.render);
    let render: Vec2 = Vec2::new(dispatch.render.0 as f32, dispatch.render.1 as f32);
    let display: Vec2 = Vec2::new(dispatch.display.0 as f32, dispatch.display.1 as f32);

    Self {
      render_size: render,
      display_size: display,
      jitter: -dispatch.jitter,
      previous_jitter: -dispatch.previous_jitter,
      downscale: render / display,
      shading_size: Vec2::new(shading.0 as f32, shading.1 as f32),
      // Reversed depth: `d = n (f - z) / (z (f - n))`, so `z = (n f / (f - n)) / (d + n / (f - n))`.
      device_to_view: Vec4::new(
        -near / (far - near),
        near * far / (far - near),
        1.0 / view.projection.x_axis.x,
        1.0 / view.projection.y_axis.y,
      ),
      jitter_phase_count: dispatch.phases as f32,
      frame_index: dispatch.frame_index as f32,
      velocity_factor: Self::VELOCITY_FACTOR,
      hdr: f32::from(u8::from(dispatch.is_hdr)),
      delta_pre_exposure: 1.0,
      first_person_depth: dispatch.first_person.map_or(1.0, FirstPersonLens::get_least_depth),
      _pad: [0.0; 2],
      // Ahead is `-z` in view space.
      previous_view_depth: -(dispatch.previous_view * view.view.inverse()).row(2),
    }
  }

  /// Returns the constants for colour written at `delta` times the last frame's pre-exposure.
  pub(crate) fn with_delta_pre_exposure(self, delta: f32) -> Self {
    Self {
      delta_pre_exposure: delta,
      ..self
    }
  }

  /// Returns the size of the shading change: half the drawn size, truncated, at least one.
  pub(crate) fn get_shading_size((width, height): (u32, u32)) -> (u32, u32) {
    ((width / 2).max(1), (height / 2).max(1))
  }
}
