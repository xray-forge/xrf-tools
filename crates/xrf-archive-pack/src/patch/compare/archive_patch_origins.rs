use xrf_collections::HashMap;
use xrf_vfs::XrayAssetContainer;

use crate::patch::compare::ArchivePatchOrigin;

/// Distinct origins of a comparison, in the order they were first seen.
#[derive(Debug, Default)]
pub(crate) struct ArchivePatchOrigins {
  entries: Vec<ArchivePatchOrigin>,
  positions: HashMap<ArchivePatchOrigin, u32>,
}

impl ArchivePatchOrigins {
  /// Returns the index of `container`, adding it when it is new.
  pub(crate) fn intern(&mut self, container: &XrayAssetContainer) -> u32 {
    let origin: ArchivePatchOrigin = ArchivePatchOrigin::from(container);

    if let Some(position) = self.positions.get(&origin) {
      return *position;
    }

    let position: u32 = self.entries.len() as u32;

    self.entries.push(origin.clone());
    self.positions.insert(origin, position);

    position
  }

  /// Returns the origins, in the order of their indices.
  pub(crate) fn into_entries(self) -> Vec<ArchivePatchOrigin> {
    self.entries
  }
}
