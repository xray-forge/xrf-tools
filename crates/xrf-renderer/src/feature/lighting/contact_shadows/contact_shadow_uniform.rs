use xrf_math::glam::{UVec2, Vec4};
use xrf_renderer_contract::RenderContactShadowSettings;
use xrf_renderer_core::ShaderStruct;

use crate::feature::lighting::contact_shadows::contact_grass::ContactGrass;
use crate::pass::view::noise_turn::NoiseTurn;

/// The share of the drawn height a ray spans at most, however near the surface it leaves.
const MAX_REACH: f32 = 0.125;

/// What the contact shadows' march reads, as `shaders/common/contact_march.wgsl` takes it: the sun's pass and the
/// local lights' alike.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "ContactShadows")]
pub(crate) struct ContactShadowUniform {
  /// Towards the sun, in view space.
  pub to_sun: Vec4,
  pub length: f32,
  pub intensity: f32,
  pub thickness: f32,
  pub steps: u32,
  /// Drawn pixels a ray spans at most.
  pub reach: f32,
  /// Pixels the noise is moved by this frame.
  pub noise: f32,
  /// Local lights each pixel marches towards at most: none for the sun's alone.
  pub lights: u32,
  /// Frame texels across each texel of the sun's target stands for: one at the frame's size, two at half of it.
  pub stride: u32,
  /// How grass hides a ray (`ContactGrass`).
  pub grass_reach: f32,
  pub grass_fade_from: f32,
  pub grass_strength: f32,
  /// The share of the sun the trees' leaves hide.
  pub foliage_strength: f32,
  /// The texel of each two by two a half-size march starts from, cycled with the noise's frames so a temporal resolve
  /// covers the block; fixed where the noise holds still.
  pub phase: UVec2,
  pub _pad: [u32; 2],
}

impl ContactShadowUniform {
  /// The settings towards the sun and as many local lights as they march towards, over a drawing `height` pixels tall,
  /// on the noise's `frame`, grass hiding a ray as `grass` says and the trees' leaves the sun by `foliage_strength`, the
  /// sun's at the frame's size where `is_full_size`, else at half of it.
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
      intensity: settings.intensity.min(1.0),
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
