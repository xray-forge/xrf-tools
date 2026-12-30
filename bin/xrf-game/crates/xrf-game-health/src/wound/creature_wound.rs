use xrf_collections::BTreeMap;
use xrf_game_contract::DamageTypeId;
use xrf_game_serialization::StateSerialize;

/// Wound of a creature on one bone, X-Ray's `CWound`. It keeps a size for each damage type that opened it. The creature
/// bleeds by the sizes, which shrink with time.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct CreatureWound {
  /// Name of the struck bone in X-Ray's form. `None` for a hit on no bone.
  pub bone: Option<String>,
  sizes: BTreeMap<DamageTypeId, f32>,
}

impl CreatureWound {
  /// Greatest size of one damage type of a wound (`WOUND_MAX`).
  pub const MAX_SIZE: f32 = 10.0;

  /// Greatest size that counts as closed (`EPS` of `fis_zero`).
  const NONE: f32 = 1e-7;

  /// Creates a wound without size on `bone`.
  pub fn new(bone: Option<String>) -> Self {
    Self {
      bone,
      sizes: BTreeMap::new(),
    }
  }

  /// Returns the size that hits of `damage_type` opened.
  pub fn get_size_of(&self, damage_type: DamageTypeId) -> f32 {
    self.sizes.get(&damage_type).copied().unwrap_or_default()
  }

  /// Returns the size of all damage types together (`TotalSize`), by which the creature bleeds.
  pub fn get_size(&self) -> f32 {
    // The fold starts at 0, because `sum` starts floats at -0.
    self.sizes.values().fold(0.0, |total, size| total + size)
  }

  /// Returns whether the wound is closed, with no size left.
  pub fn is_closed(&self) -> bool {
    self.get_size().abs() < Self::NONE
  }

  /// Widens the wound by `size` of `damage_type`, up to the greatest size (`AddHit`).
  pub fn open(&mut self, damage_type: DamageTypeId, size: f32) {
    let wound: &mut f32 = self.sizes.entry(damage_type).or_default();

    *wound = (*wound + size).clamp(0.0, Self::MAX_SIZE);
  }

  /// Closes every damage type by `amount` (`Incarnation`). One left below `min_size` closes at once.
  pub fn close(&mut self, amount: f32, min_size: f32) {
    if self.is_closed() {
      self.sizes.clear();

      return;
    }

    self.sizes.retain(|_, size| {
      *size -= amount;

      *size > 0.0 && *size >= min_size
    });
  }
}
