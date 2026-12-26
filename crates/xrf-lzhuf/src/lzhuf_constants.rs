//! Constants of the X-Ray LZHUF codec, with their names in `xrCore/LzHuf.cpp`.

/// Sliding history window, in bytes (`N`). Must be a power of two, because distances are masked, not compared.
pub(crate) const RING_BUFFER_SIZE: usize = 4096;

/// Longest match a single command can encode (`F`).
pub(crate) const MATCH_LENGTH_MAX: usize = 60;

/// Longest repeat that is still cheaper as literals (`THRESHOLD`).
pub(crate) const MATCH_LENGTH_THRESHOLD: usize = 2;

/// First command code that means a copy from history; lower codes are literal bytes.
pub(crate) const MATCH_CODE_BASE: u16 = 256;

/// Leaf count of the tree (`N_CHAR`): the literal bytes and every match length that can be coded.
pub(crate) const LEAF_COUNT: usize = 256 - MATCH_LENGTH_THRESHOLD + MATCH_LENGTH_MAX;

/// Node count of the adaptive tree (`T`), a full binary tree over [`LEAF_COUNT`] leaves.
pub(crate) const NODE_COUNT: usize = LEAF_COUNT * 2 - 1;

/// Root frequency that forces a tree rebuild (`MAX_FREQ`).
///
/// X-Ray halves the 32768 of standard LHA `-lh1-`, and every rebuild gives different code lengths. A stock LHA decoder
/// therefore reads the first 16384 symbols of an X-Ray stream correctly and garbage after them.
pub(crate) const REBUILD_FREQUENCY_LIMIT: u16 = 0x4000;

/// Byte the history window is filled with before the first byte, as `Encode` and `Decode` fill `text_buf`. It defines
/// back-references into history that was never written.
pub(crate) const RING_BUFFER_FILLER: u8 = b' ';

/// Length of the little-endian `u32` decompressed size before an X-Ray LZHUF stream.
pub(crate) const DECOMPRESSED_SIZE_HEADER_LENGTH: usize = 4;
