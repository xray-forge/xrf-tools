use xrf_game_contract::HitKind;
use xrf_game_serialization::StateSerialize;

/// Wound of a creature on one bone, X-Ray's `CWound`. It keeps a size for each hit kind that opened it. The creature
/// bleeds by the sizes, which shrink with time.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct CreatureWound {
  /// Name of the struck bone in X-Ray's form. `None` for a hit on no bone.
  pub bone: Option<String>,
  sizes: [f32; HitKind::ALL.len()],
}

impl CreatureWound {
  /// Greatest size of one hit kind of a wound (`WOUND_MAX`).
  pub const MAX_SIZE: f32 = 10.0;

  /// Greatest size that counts as closed (`EPS` of `fis_zero`).
  const NONE: f32 = 1e-7;

  /// Creates a wound without size on `bone`.
  pub fn new(bone: Option<String>) -> Self {
    Self {
      bone,
      sizes: [0.0; HitKind::ALL.len()],
    }
  }

  /// Returns the size that hits of `kind` opened.
  pub fn get_size_of(&self, kind: HitKind) -> f32 {
    self.sizes[kind.get_index()]
  }

  /// Returns the size of all kinds together (`TotalSize`), by which the creature bleeds.
  pub fn get_size(&self) -> f32 {
    // The fold starts at 0, because `sum` starts floats at -0.
    self.sizes.iter().fold(0.0, |total, size| total + size)
  }

  /// Returns whether the wound is closed, with no size left.
  pub fn is_closed(&self) -> bool {
    self.get_size().abs() < Self::NONE
  }

  /// Widens the wound by `size` of `kind`, up to the greatest size (`AddHit`).
  pub fn open(&mut self, kind: HitKind, size: f32) {
    let wound: &mut f32 = &mut self.sizes[kind.get_index()];

    *wound = (*wound + size).clamp(0.0, Self::MAX_SIZE);
  }

  /// Closes every kind by `amount` (`Incarnation`). A kind left below `min_size` closes at once.
  pub fn close(&mut self, amount: f32, min_size: f32) {
    if self.is_closed() {
      self.sizes = [0.0; HitKind::ALL.len()];

      return;
    }

    for size in &mut self.sizes {
      *size -= amount;

      if *size < min_size {
        *size = 0.0;
      }
    }
  }
}
