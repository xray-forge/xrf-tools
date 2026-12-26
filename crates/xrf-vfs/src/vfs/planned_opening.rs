use xrf_archive::ArchiveDataRoot;

use crate::mount::XrayMountId;

/// Mount of a planned source, with its data root.
#[derive(Clone, Debug)]
pub(crate) struct PlannedOpening {
  pub(crate) id: XrayMountId,
  pub(crate) data_root: ArchiveDataRoot,
}
