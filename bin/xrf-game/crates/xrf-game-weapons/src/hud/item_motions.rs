use xrf_collections::BTreeMap;

/// Motions of a weapon's first-person model by lowercase name, for a [`crate::WeaponMotionCheck`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemMotions {
  ends: BTreeMap<String, Option<f32>>,
}

impl ItemMotions {
  /// Creates the motions of a model, each with the seconds it plays for at its own rate; `None` for one that loops.
  pub fn new(motions: impl IntoIterator<Item = (String, Option<f32>)>) -> Self {
    Self {
      ends: motions.into_iter().collect(),
    }
  }

  /// Returns whether the model has the motion `name`.
  pub fn has(&self, name: &str) -> bool {
    self.ends.contains_key(name)
  }

  /// Returns the seconds that the motion `name` plays for at its own rate; `None` for one that loops or is missing.
  pub fn find_end(&self, name: &str) -> Option<f32> {
    self.ends.get(name).copied().flatten()
  }

  pub fn is_empty(&self) -> bool {
    self.ends.is_empty()
  }
}
