use crate::path::XrayLogicalPath;

/// Kind of data an input reads.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum XrayInputKind {
  /// Content of a logical path in the source that holds it, or its absence.
  File(XrayLogicalPath),
  /// Paths anywhere under a directory; `None` is the logical root.
  Listing(Option<XrayLogicalPath>),
}
