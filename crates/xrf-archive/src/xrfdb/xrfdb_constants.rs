//! The numbers of the `.xrfdb` layout.

/// The bytes every `.xrfdb` volume starts with. Read as a `.db` chunk id they are none a volume holds.
pub(crate) const XRFDB_MAGIC: [u8; 8] = *b"XRFDB\0\0\0";

/// The one layout these tools read and write. A volume of any other is refused and packed again, never converted.
pub(super) const XRFDB_VERSION: u32 = 1;

/// Largest block a volume may declare, which bounds what reading a part of one has to hold.
pub(super) const BLOCK_SIZE_MAX: u32 = 16 * 1024 * 1024;

/// Most unpacked or stored bytes the entries of one volume may add up to, 8 PiB: the largest whole number JavaScript
/// holds exactly, and far enough from the end of a `u64` for the sums over a set of volumes.
pub(super) const ENTRIES_SIZE_MAX: u64 = 1 << 53;
