use xrf_math::Vector3d;

use crate::bump::bump_vector::BumpVector;

/// Cache of packed normals by slope, which saves searching for a repeated slope again.
///
/// A height is bytes, so its slopes repeat: between half and all of a shipped texture's are found here. Each slope has
/// one slot, and a new slope replaces the old one.
pub(crate) struct BumpNormalCache {
  slots: Vec<BumpNormalSlot>,
}

impl BumpNormalCache {
  /// Slots, as a power of two; four times as many find little more.
  const SLOT_BITS: u32 = 14;

  pub(crate) fn new() -> Self {
    Self {
      slots: vec![BumpNormalSlot::of(0.0, 0.0); 1 << Self::SLOT_BITS],
    }
  }

  /// Returns the packed normal of a surface that climbs `du` along the texture and `dv` down it.
  ///
  /// The normal is `(-du, -dv, 1)`, the cross product of the slope vectors `(1, 0, du)` and `(0, 1, dv)`.
  pub(crate) fn get_packed(&mut self, du: f32, dv: f32) -> [u8; 3] {
    let slopes: [u32; 2] = [du.to_bits(), dv.to_bits()];
    let slot: &mut BumpNormalSlot = &mut self.slots[Self::slot_of(slopes)];

    if slot.slopes != slopes {
      *slot = BumpNormalSlot::of(du, dv);
    }

    slot.packed
  }

  fn slot_of([du, dv]: [u32; 2]) -> usize {
    let mixed: u32 = (du.wrapping_mul(0x9E37_79B1) ^ dv.wrapping_mul(0x85EB_CA77)).wrapping_mul(0x9E37_79B1);

    (mixed >> (u32::BITS - Self::SLOT_BITS)) as usize
  }
}

/// Slope and its normal.
#[derive(Clone, Copy)]
struct BumpNormalSlot {
  /// Bits of both slopes, compared exactly.
  slopes: [u32; 2],
  packed: [u8; 3],
}

impl BumpNormalSlot {
  fn of(du: f32, dv: f32) -> Self {
    let magnitude: f32 = (du * du + dv * dv + 1.0).sqrt();

    Self {
      slopes: [du.to_bits(), dv.to_bits()],
      packed: BumpVector::pack(&Vector3d::new(-du / magnitude, -dv / magnitude, 1.0 / magnitude)),
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::bump::bump_normal_cache::{BumpNormalCache, BumpNormalSlot};

  #[test]
  fn answers_as_the_search_does_whatever_was_asked_before() {
    let mut cache: BumpNormalCache = BumpNormalCache::new();

    // More slopes than slots, so some are replaced and asked for again.
    for _ in 0..2 {
      for step in 0..200u16 {
        for other in 0..200u16 {
          let (du, dv): (f32, f32) = (f32::from(step) * 0.037 - 3.7, f32::from(other) * 0.019 - 1.9);

          assert_eq!(cache.get_packed(du, dv), BumpNormalSlot::of(du, dv).packed, "{du} {dv}");
        }
      }
    }
  }

  #[test]
  fn an_empty_cache_answers_a_flat_surface() {
    assert_eq!(BumpNormalCache::new().get_packed(0.0, 0.0), [127, 127, 255]);
  }
}
