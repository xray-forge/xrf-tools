use xrf_math::glam::IVec4;
use xrf_renderer_core::ShaderStruct;

/// Level's grass as the view plants it, read by a traced hit.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "TraceGrass")]
pub(crate) struct TraceGrassUniform {
  /// Slot grid's size, then the negated world slot of its first cell.
  pub grid: IVec4,
  /// Steps across a slot's side, on which its candidates stand.
  pub steps: i32,
  /// Distance from the eye in metres at which a slot has shrunk to nothing.
  pub fade: f32,
  /// Scale of every tuft.
  pub height: f32,
  /// Number of models, 0 where no grass is drawn.
  pub model_count: u32,
  /// Steepest planted slope, in radians.
  pub slope_limit: f32,
  /// Distance in metres within which traced cards do not fade (`GrassCards::get_whole_reach`), so a water ray meets
  /// them and walks no layer; 0 where no card is traced.
  pub card_reach: f32,
  /// Share of a light the cards block (`RenderGrassSettings::get_shadow_strength`).
  pub shadow_strength: f32,
  pub _pad: f32,
}
