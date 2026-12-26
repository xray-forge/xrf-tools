use crate::input::XrayRevision;
use crate::source::XrayFileStamp;

/// Loose copy behind a retained value, with the stamp its file had when read.
#[derive(Debug)]
pub(crate) struct XrayStampedCopy {
  pub(crate) opening: u64,
  pub(crate) path: String,
  pub(crate) revision: XrayRevision,
  pub(crate) stamp: XrayFileStamp,
}
