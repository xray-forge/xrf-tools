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

/// Partitions of a bank once it is read, or why it does not read.
type BankCell = OnceLock<Result<Arc<Vec<SkeletonPart>>, String>>;

impl BankParts {
  /// Returns the partitions of a bank.
  ///
  /// # Errors
  ///
  /// Returns the reason when it does not read, the same to every model that plays it.
  pub(crate) fn read(&self, search: &XraySearch, bank: &XrayAsset) -> Result<Arc<Vec<SkeletonPart>>, String> {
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
        search
          .read_asset(bank)
          .and_then(OmfFile::read_from_bytes)
          .map(|it| Arc::new(it.bank.parts))
          .map_err(|error| error.to_string())
      })
      .clone()
  }
}
