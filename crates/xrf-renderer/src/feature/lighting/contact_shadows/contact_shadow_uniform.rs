use xrf_math::glam::{UVec2, Vec4};
use xrf_renderer_contract::RenderContactShadowSettings;
use xrf_renderer_core::ShaderStruct;

use crate::feature::lighting::contact_shadows::contact_grass::ContactGrass;
use crate::pass::view::noise_turn::NoiseTurn;

/// Longest ray, as a share of the drawn height.
const MAX_REACH: f32 = 0.125;

/// Settings of the contact shadows' march for the sun and the local lights, as `shaders/common/contact_march.wgsl`
/// takes them.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "ContactShadows")]
pub(crate) struct ContactShadowUniform {
  /// Direction towards the sun, in view space.
  pub to_sun: Vec4,
  pub length: f32,
  pub intensity: f32,
  pub thickness: f32,
  pub steps: u32,
  /// Longest ray, in drawn pixels.
  pub reach: f32,
  /// Pixels the noise is moved by this frame.
  pub noise: f32,
  /// Most local lights each pixel marches towards; zero for the sun alone.
  pub lights: u32,
  /// Frame texels across one texel of the sun's target: one at the frame's size, two at half of it.
  pub stride: u32,
  /// Grass as a caster (`ContactGrass`).
  pub grass_reach: f32,
  pub grass_fade_from: f32,
  pub grass_strength: f32,
  /// Share of the sun the trees' leaves hide.
  pub foliage_strength: f32,
  /// Texel of each two by two a half-size march starts from, cycled with the noise so a temporal resolve covers the
  /// block.
  ///
  /// It stays fixed while the noise holds still.
  pub phase: UVec2,
  pub _pad: [u32; 2],
}

impl ContactShadowUniform {
  /// Creates the settings for a drawing `height` pixels tall on the noise's `frame`.
  ///
  /// Leaves hide the sun by `foliage_strength`. The sun's march runs at the frame's size when `is_full_size`, else at
  /// half of it.
  pub(crate) fn new(
    settings: &RenderContactShadowSettings,
    to_sun: Vec4,
    height: u32,
    frame: u32,
    grass: ContactGrass,
    foliage_strength: f32,
    is_full_size: bool,
  ) -> Self {
    let turn: u32 = frame % 4;

    Self {
      to_sun,
      length: settings.length,
      intensity: settings.intensity,
      thickness: settings.thickness,
      steps: settings.steps,
      reach: (height as f32 * MAX_REACH).max(1.0),
      noise: NoiseTurn::get_gradient(frame, NoiseTurn::FRAMES),
      lights: settings.get_light_count(),
      stride: if is_full_size { 1 } else { 2 },
      grass_reach: grass.reach,
      grass_fade_from: grass.fade_from,
      grass_strength: grass.strength,
      foliage_strength,
      phase: if is_full_size {
        UVec2::ZERO
      } else {
        UVec2::new(turn & 1, turn >> 1)
      },
      _pad: [0; 2],
    }
  }
}
