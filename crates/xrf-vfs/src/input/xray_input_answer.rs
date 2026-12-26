use crate::input::XrayRevision;
use crate::mount::XrayMountId;

/// Answer of a snapshot to an input: the source that holds it and its revision there.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct XrayInputAnswer {
  pub source: Option<XrayMountId>,
  pub revision: XrayRevision,
}
