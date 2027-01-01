use xrf_math::glam::{IVec3, Vec3};

use crate::feature::scene::grass::build::grass_ring::GrassRing;

/// Inputs that decide which tufts the cards lay out (`shaders/grass/cards.wgsl`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GrassCardLayout {
  /// Slot of the eye, on every axis.
  pub slot: IVec3,
  /// Generation the ring's slots are planted under (`GrassUniform::generation`).
  pub generation: u32,
  /// Slots the ring reaches each way, which decides each slot's cell (`GrassUniform::reach`).
  pub ring_reach: i32,
  /// Reach of the cards from the eye, in metres.
  pub reach: f32,
}

impl GrassCardLayout {
  /// Returns the slot of `eye`, given in the engine's space.
  pub(crate) fn get_slot(eye: Vec3) -> IVec3 {
    (eye / GrassRing::SLOT_METERS + 0.5).floor().as_ivec3()
  }

  /// Returns the farthest the eye moves within its slot, the slot's diagonal in metres, so a layout holds every tuft
  /// that may come into reach before the next one.
  pub(crate) fn get_lead() -> f32 {
    GrassRing::SLOT_METERS * 3.0_f32.sqrt()
  }

  /// Returns whether the ring can plant what `self` adds to `last` within one frame's budget: the same planting and
  /// cells, at most one slot away.
  pub(crate) fn is_step_from(&self, last: &Self) -> bool {
    self.generation == last.generation
      && self.ring_reach == last.ring_reach
      && (self.slot - last.slot).abs().max_element() <= 1
  }
}
