use serde::Serialize;

/// Identity of a mount within one VFS. Scopes select mounts by it, because labels need not be unique.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct XrayMountId(pub(crate) usize);
