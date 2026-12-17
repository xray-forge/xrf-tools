use xrf_math::Vector3d;

use crate::bump::bump_vector::BumpVector;

/// The packed normals of the slopes met last, so a slope that comes again is not searched for again.
///
/// A height is bytes, so a texture's slopes repeat: between half and all of a shipped one's are found here. A slope has
/// one slot, which it takes from whichever held it before.
pub(crate) struct BumpNormalCache {
  slots: Vec<BumpNormalSlot>,
}

impl BumpNormalCache {
  /// Slots, as a power of two: four times as many find little more.
  const SLOT_BITS: u32 = 14;

  pub(crate) fn new() -> Self {
    Self {
      slots: vec![BumpNormalSlot::of(0.0, 0.0); 1 << Self::SLOT_BITS],
    }
  }

  /// The normal of a surface that climbs `du` along the texture and `dv` down it, as the bytes it is stored in.
  ///
  /// The cross product of the two slope vectors `(1, 0, du)` and `(0, 1, dv)` is `(-du, -dv, 1)`, so a flat region
  /// answers straight up and a steep one leans against the slope.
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

/// One slope and its normal.
#[derive(Clone, Copy)]
struct BumpNormalSlot {
  /// Both slopes' bits, so no two that differ in the last one share an answer.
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

    // More slopes than there are slots, so some are driven out and asked for again.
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
