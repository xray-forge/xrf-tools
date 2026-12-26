//! Description of an entry: its format, the files it refers to, and the reason when it has none.

mod archive_bounds;
mod archive_describe_error;
mod archive_describe_scope;
mod archive_file_description;
mod archive_format_description;
mod archive_reference;
mod archive_reference_status;

pub(crate) use archive_bounds::ArchiveBounds;
pub(crate) use archive_describe_error::ArchiveDescribeError;
pub(crate) use archive_describe_scope::ArchiveDescribeScope;
pub(crate) use archive_file_description::ArchiveFileDescription;
pub(crate) use archive_format_description::ArchiveFormatDescription;
pub(crate) use archive_reference::ArchiveReference;
pub(crate) use archive_reference_status::ArchiveReferenceStatus;
