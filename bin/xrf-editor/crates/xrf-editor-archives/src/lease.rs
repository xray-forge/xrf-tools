//! Exclusion group shared by the commands that publish archives.

/// Exclusion group of packing and patching, which never run together even with different output directories.
pub(crate) const PUBLISH_ACTION_GROUP: &str = "archives.publish";
