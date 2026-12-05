use xrf_game_objects::{StateDigest, StateHasher};

use crate::hit::hit_kind::HitKind;

/// A creature's wound on one bone, `CWound`: a size for each hit kind that opened it, which the creature bleeds by and
/// which closes with time.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureWound {
  /// The bone struck, as X-Ray names it; `None` for a hit on no bone.
  pub bone: Option<String>,
  sizes: [f32; HitKind::ALL.len()],
}

impl StateDigest for CreatureWound {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { bone, sizes } = self;

    bone.digest(hasher);
    sizes.digest(hasher);
  }
}

impl CreatureWound {
  /// The size no kind of a wound grows past (`WOUND_MAX`).
  pub const MAX_SIZE: f32 = 10.0;

  /// A size this small is none (`fis_zero` with X-Ray's `EPS`).
  const NONE: f32 = 1e-7;

  /// Creates a wound on `bone` of no size.
  pub fn new(bone: Option<String>) -> Self {
    Self {
      bone,
      sizes: [0.0; HitKind::ALL.len()],
    }
  }

  /// Returns the size `kind` opened.
  pub fn get_size_of(&self, kind: HitKind) -> f32 {
    self.sizes[kind.get_index()]
  }

  /// Returns the size of every kind together (`TotalSize`), which the creature bleeds by.
  pub fn get_size(&self) -> f32 {
    // Folded from 0, as `sum` starts floats at -0.
    self.sizes.iter().fold(0.0, |total, size| total + size)
  }

  /// Whether it has closed: no size left.
  pub fn is_closed(&self) -> bool {
    self.get_size().abs() < Self::NONE
  }

  /// Widens it by `size` of `kind` (`AddHit`), held between none and the most.
  pub fn open(&mut self, (kind, size): (HitKind, f32)) {
    let wound: &mut f32 = &mut self.sizes[kind.get_index()];

    *wound = (*wound + size).clamp(0.0, Self::MAX_SIZE);
  }

  /// Closes every kind by `amount` (`Incarnation`), a kind left below `min_size` closing whole.
  pub fn close(&mut self, (amount, min_size): (f32, f32)) {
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
