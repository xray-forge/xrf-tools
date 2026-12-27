//! Changes to a VFS snapshot: a transaction committed to disk ([`XrayVfs::commit`](crate::XrayVfs::commit)), or changes
//! already on disk applied ([`XrayVfs::apply`](crate::XrayVfs::apply)). Both return the next snapshot and what changed.

mod disk;
mod transaction;
mod xray_change;
mod xray_change_kind;
mod xray_change_set;
mod xray_disk_reading;
mod xray_vfs_commit;
mod xray_vfs_disk_check;
mod xray_walked_mount;

pub(crate) use disk::XrayDiskJournal;
pub use transaction::XrayTransaction;
pub use xray_change::XrayChange;
pub use xray_change_kind::XrayChangeKind;
pub use xray_change_set::XrayChangeSet;
pub use xray_disk_reading::XrayDiskReading;
pub(crate) use xray_walked_mount::XrayWalkedMount;
