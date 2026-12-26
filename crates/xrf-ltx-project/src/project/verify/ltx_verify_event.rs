use std::path::Path;

use xrf_vfs::XrayLogicalPath;

/// Event a verification passes to its listener while it runs, built only when there is a listener.
#[derive(Clone, Copy, Debug)]
pub enum LtxVerifyEvent<'e> {
  /// A field checked against its section's scheme, with the entry point being verified and its path.
  FieldChecked {
    entry: &'e XrayLogicalPath,
    path: &'e Path,
    section: &'e str,
    field: &'e str,
  },
}
