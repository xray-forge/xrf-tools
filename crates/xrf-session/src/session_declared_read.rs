use xrf_vfs::XrayInputRecord;

use crate::session_part_id::SessionPartId;

/// A read that declared the parts it reads ([`crate::SessionParts::read_declared`]), known by the record its search
/// adds to.
pub(crate) struct SessionDeclaredRead {
  pub(crate) record: XrayInputRecord,
  pub(crate) name: &'static str,
  pub(crate) dependencies: &'static [SessionPartId],
}
