use serde::{Deserialize, Serialize};
use xrf_collections::HashSet;

use crate::asset::XrayAssetType;

/// Asset kinds a VFS snapshot may retain after parsing, and how many bytes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayCachePolicy {
  kinds: HashSet<XrayAssetType>,
  /// Last-resort limit on retained bytes, not a working budget.
  budget: Option<u64>,
  /// Whether the store warns the first time the budget makes it drop or refuse a value.
  #[serde(default)]
  warns_when_full: bool,
}

impl XrayCachePolicy {
  /// Retains nothing; every read parses.
  pub fn none() -> Self {
    Self::default()
  }

  /// Retains motions, configs, spawn files and scripts, which several verification checks each read whole.
  pub fn verification() -> Self {
    Self::none()
      .with(XrayAssetType::Omf)
      .with(XrayAssetType::Ltx)
      .with(XrayAssetType::Spawn)
      .with(XrayAssetType::Script)
  }

  /// Retains configs only.
  pub fn configs() -> Self {
    Self::none().with(XrayAssetType::Ltx)
  }

  /// Retains visuals, motions, textures and their descriptors, which an editing session reopens constantly.
  pub fn editing() -> Self {
    Self::none()
      .with(XrayAssetType::Ogf)
      .with(XrayAssetType::Omf)
      .with(XrayAssetType::Dds)
      .with(XrayAssetType::Thm)
  }

  /// Retains one more kind.
  pub fn with(mut self, kind: XrayAssetType) -> Self {
    self.kinds.insert(kind);

    self
  }

  /// Limits retained bytes, measured as the source length of everything held.
  ///
  /// # Determinism
  ///
  /// With a budget, `entries`, `bytes` and `refused` can differ between runs over the same inputs, because what can be
  /// dropped depends on which values other threads hold at that moment. Without one, they depend on the inputs alone
  /// and can be compared across runs and worker counts.
  pub fn with_budget(mut self, bytes: u64) -> Self {
    self.budget = Some(bytes);

    self
  }

  /// Warns the first time the budget makes the store drop or refuse a value, for a session sized to hold everything it
  /// reads.
  pub fn with_full_warning(mut self) -> Self {
    self.warns_when_full = true;

    self
  }

  pub fn is_allowed(&self, kind: XrayAssetType) -> bool {
    self.kinds.contains(&kind)
  }

  pub fn get_budget(&self) -> Option<u64> {
    self.budget
  }

  pub fn warns_when_full(&self) -> bool {
    self.warns_when_full
  }

  /// Returns whether this policy retains nothing.
  pub fn is_empty(&self) -> bool {
    self.kinds.is_empty()
  }
}
