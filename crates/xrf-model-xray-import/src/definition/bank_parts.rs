use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use xray_omf::OmfFile;
use xray_skeleton::SkeletonPart;
use xrf_collections::HashMap;
use xrf_vfs::{XrayAsset, XraySearch};

/// Partitions of the motion banks that models play, each bank read once.
#[derive(Default)]
pub(crate) struct BankParts {
  banks: Mutex<HashMap<String, Arc<BankCell>>>,
}

/// Partitions of a bank once it is read, or `None` for one that does not read.
type BankCell = OnceLock<Option<Arc<Vec<SkeletonPart>>>>;

impl BankParts {
  /// Returns the partitions of a bank, or `None` when it does not read.
  pub(crate) fn read(&self, search: &XraySearch, bank: &XrayAsset) -> Option<Arc<Vec<SkeletonPart>>> {
    // The lock is held only here, since reading a bank takes long. A panic cannot leave the map half-written.
    let cell: Arc<BankCell> = Arc::clone(
      self
        .banks
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(bank.get_logical_path().as_str().to_owned())
        .or_default(),
    );

    cell
      .get_or_init(|| {
        let bank: OmfFile = OmfFile::read_from_bytes(search.read_asset(bank).ok()?).ok()?;

        Some(Arc::new(bank.bank.parts))
      })
      .clone()
  }
}
