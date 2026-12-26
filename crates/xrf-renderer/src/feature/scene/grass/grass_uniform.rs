use xrf_math::glam::{IVec2, IVec4, Vec4};
use xrf_renderer_core::ShaderStruct;

/// Camera and planting settings in `CDetailManager`'s terms, as `shaders/grass/planting.wgsl` reads them.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "GrassParams")]
pub(crate) struct GrassUniform {
  /// Eye in the engine's space, which is renderer space with `z` negated. `w` is 1 where tufts shrink with distance,
  /// and 0 under an orthographic lens, where slots are measured flat and none shrinks, so a level map's tiles meet.
  pub eye: Vec4,
  /// View's six inward planes, in renderer space.
  pub planes: [Vec4; 6],
  /// Slot of the camera on each axis, `iFloor(EYE / dm_slot_size + 0.5)`.
  pub center: IVec2,
  /// `dm_size`: slots planted each way from the camera's.
  pub reach: i32,
  /// `d_size`: steps across a slot; candidates are one more than that each way.
  pub steps: i32,
  /// Grid's size in slots, then the negated world slot of its first cell.
  pub grid: IVec4,
  /// `dm_fade`: distance from the eye in metres at which a slot has shrunk to nothing.
  pub fade: f32,
  /// Farthest a candidate is moved off its step, `density / 1.7`.
  pub jitter: f32,
  /// Scale of every tuft, `ps_current_detail_height`.
  pub height: f32,
  /// `r_ssaDISCARD`, as the static cull compares it.
  pub discard_below: f32,
  /// Generation of the planting, raised when its inputs change so every slot is planted again.
  pub generation: u32,
  /// Most tufts in a cell, then the ring's bands, the list capacity and the model count.
  pub per_cell: u32,
  pub bands: u32,
  pub capacity: u32,
  pub model_count: u32,
  /// Reach of the largest tuft past its ground at a height of 1, in metres.
  pub tuft_reach: f32,
  /// Steepest planted slope in radians, thinning over the last fifth; a right angle for no limit.
  pub slope_limit: f32,
  /// Reach of the cards from the eye and the length of the fade at its end, in metres, then the slots the reach spans
  /// each way (`GrassCards::get_slots`).
  pub card_reach: f32,
  pub card_fade: f32,
  pub card_slots: i32,
  /// Distance from the eye in metres past which the cards thin out (`GrassCards::get_thin_from`).
  pub card_thin_from: f32,
  /// Most stale slots planted this frame, nearest first (`GrassView::get_budget`).
  pub budget: u32,
  /// Metres the eye may move before the cards are laid out again (`GrassCardLayout::get_lead`), 0 where they are laid
  /// out every frame.
  pub card_lead: f32,
  pub _pad: [u32; 3],
}
