use crate::mount::XrayMountId;
use crate::source::XraySourceKind;

/// Mounts a lookup scope selects.
#[derive(Clone, Debug, Default, Hash, PartialEq, Eq)]
pub(crate) enum XrayMountSelection {
  /// Every mount, in mount order.
  #[default]
  All,
  /// Only the named mounts, in the order given, so a plan that reuses an earlier mount keeps its own order.
  Only(Vec<XrayMountId>),
  /// Only mounts that can be written to, so no archives.
  Writable,
  /// Only mounts of one kind.
  OfKind(XraySourceKind),
}
