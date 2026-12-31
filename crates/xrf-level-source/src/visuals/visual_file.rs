use xrf_vfs::XrayAsset;

use crate::visuals::authored_file::AuthoredFile;

/// File that the name of a visual stands for.
pub(crate) enum VisualFile {
  Xray(XrayAsset),
  Authored(AuthoredFile),
}
