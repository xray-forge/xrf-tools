use xrf_math::glam::{IVec3, Vec3};

use crate::feature::scene::grass::build::grass_ring::GrassRing;

/// What decides which tufts the cards lay out (`shaders/grass/cards.wgsl`), alike from frame to frame while it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GrassCardLayout {
  /// The slot the eye stands in, on every axis.
  pub slot: IVec3,
  /// What the ring's slots are planted under (`GrassUniform::generation`).
  pub generation: u32,
  /// Slots the ring reaches each way, which decide the cell each slot is kept in (`GrassUniform::reach`).
  pub ring_reach: i32,
  /// Metres from the eye the cards reach.
  pub reach: f32,
}

impl GrassCardLayout {
  /// The slot `eye`, in the engine's space, stands in.
  pub(crate) fn get_slot(eye: Vec3) -> IVec3 {
    (eye / GrassRing::SLOT_METERS + 0.5).floor().as_ivec3()
  }

  /// Metres the eye moves at most within its slot: the slot's own diagonal, so a layout holds every tuft that may come
  /// within the cards' reach before the next.
  pub(crate) fn get_lead() -> f32 {
    GrassRing::SLOT_METERS * 3.0_f32.sqrt()
  }

  /// Whether the ring plants all `self` asks past `last` within a frame's budget: the same planting in the same cells,
  /// a slot's step off at most.
  pub(crate) fn is_step_from(&self, last: &Self) -> bool {
    self.generation == last.generation
      && self.ring_reach == last.ring_reach
      && (self.slot - last.slot).abs().max_element() <= 1
  }
}
