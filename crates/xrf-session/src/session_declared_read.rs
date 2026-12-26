use xrf_vfs::XrayInputRecord;

use crate::session_part_id::SessionPartId;

/// Running declared read ([`crate::SessionParts::read_declared`]), identified by the record its search adds to.
pub(crate) struct SessionDeclaredRead {
  pub(crate) record: XrayInputRecord,
  pub(crate) name: &'static str,
  pub(crate) dependencies: &'static [SessionPartId],
}
