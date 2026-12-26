//! Constants of the `.xrfdb` layout.

/// First bytes of every `.xrfdb` volume. Read as a `.db` chunk id, they match none a volume holds.
pub(crate) const XRFDB_MAGIC: [u8; 8] = *b"XRFDB\0\0\0";

/// Only layout version read and written. A volume of another version is refused and has to be packed again.
pub(super) const XRFDB_VERSION: u32 = 1;

/// Largest block size a volume may declare, which bounds the memory a partial read needs.
pub(super) const BLOCK_SIZE_MAX: u32 = 16 * 1024 * 1024;

/// Largest sum of the unpacked or stored bytes of one volume's entries, 8 PiB. JavaScript represents every whole number
/// up to it exactly, and sums over a set of volumes stay far from overflowing a `u64`.
pub(super) const ENTRIES_SIZE_MAX: u64 = 1 << 53;
