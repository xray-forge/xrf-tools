use xrf_archive::ArchiveDataRoot;

use crate::mount::XrayMountId;

/// Mount a planned source produced and its data root.
#[derive(Clone, Debug)]
pub(crate) struct PlannedOpening {
  pub(crate) id: XrayMountId,
  pub(crate) data_root: ArchiveDataRoot,
}
