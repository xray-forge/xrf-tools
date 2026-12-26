use xrf_math::glam::Vec2;
use xrf_renderer_contract::{RenderFog, RenderViewOptions};
use xrf_renderer_core::ShaderStruct;

/// Settings of a fog scattering stage, as `shaders/frame/fog_scattering.wgsl` takes them.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "FogScattering")]
pub(crate) struct FogScatteringUniform {
  /// Size of the stage's target, in texels.
  pub size: Vec2,
  /// Strength with which bright parts of the frame blur into the fog, from zero to one.
  pub intensity: f32,
  /// Clock of the blur's debanding noise, in seconds within `NOISE_PERIOD`.
  pub time: f32,
  /// Whether the stage reads the scene as held and has to convert it to the values shown; true for the first blur.
  pub is_reading_scene: u32,
  pub _pad: u32,
}

impl FogScatteringUniform {
  /// Seconds after which the debanding noise's clock repeats. The noise has no pattern in time, so any period works.
  pub(crate) const NOISE_PERIOD: f64 = 3600.0;

  /// Returns the stages for a frame `size` texels across, or none when the view does not scatter.
  ///
  /// A view does not scatter without weather `fog`, with the scattering off, or when it is unlit or wireframe.
  pub(crate) fn for_view(
    options: &RenderViewOptions,
    fog: Option<&RenderFog>,
    size: (u32, u32),
    time: f32,
  ) -> Option<[Self; 3]> {
    let settings = &options.features.fog;

    (fog.is_some()
      && options.show.is_fogged
      && options.mode.is_lit
      && !options.mode.is_wireframe
      && settings.is_scattered())
    .then(|| Self::stages(size, settings.scattering, time))
  }

  /// Creates the settings of the quarter-size blur, the half-size blur and the full-size scattering.
  ///
  /// The first blur converts the scene to the values shown, so the eight-bit blurs clip nothing the tonemap would keep.
  pub(crate) fn stages((width, height): (u32, u32), intensity: f32, time: f32) -> [Self; 3] {
    [4, 2, 1].map(|ratio: u32| Self {
      size: Vec2::new(width.div_ceil(ratio) as f32, height.div_ceil(ratio) as f32),
      intensity: intensity.clamp(0.0, 1.0),
      time,
      is_reading_scene: u32::from(ratio == 4),
      _pad: 0,
    })
  }
}
