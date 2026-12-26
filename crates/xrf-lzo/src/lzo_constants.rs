//! LZO1X instruction set. An instruction copies a match and then up to three literals, counted by the lowest two bits
//! of the match's bytes, or a longer run of literals. The meaning of its first byte depends on its value and on the
//! literals before it.

/// Lowest first byte of a match of 3 to 8 bytes at most [`NEAR_DISTANCE_MAX`] back (`M2`).
pub(crate) const NEAR_MARKER: u8 = 0x40;

/// Lowest first byte of a match at most [`MIDDLE_DISTANCE_MAX`] back (`M3`).
pub(crate) const MIDDLE_MARKER: u8 = 0x20;

/// Lowest first byte of a match up to [`FAR_DISTANCE_MAX`] back (`M4`), and of the instruction that ends a stream.
pub(crate) const FAR_MARKER: u8 = 0x10;

/// Instruction that ends every stream: a far match of three bytes with a zero distance.
pub(crate) const END_OF_STREAM: [u8; 3] = [FAR_MARKER | 1, 0, 0];

pub(crate) const NEAR_DISTANCE_MAX: usize = 0x800;
pub(crate) const MIDDLE_DISTANCE_MAX: usize = 0x4000;
pub(crate) const FAR_DISTANCE_MAX: usize = 0xbfff;

/// Farthest distance of a three-byte match after a run of literals, which starts just past [`NEAR_DISTANCE_MAX`]
/// (`M1`).
pub(crate) const AFTER_RUN_DISTANCE_MAX: usize = NEAR_DISTANCE_MAX + 0x400;

/// Longest near match.
pub(crate) const NEAR_LENGTH_MAX: usize = 8;

/// Added to every length in a middle or far instruction.
pub(crate) const LENGTH_BASE: usize = 2;

/// Largest length in a middle instruction's first byte; longer ones continue in the bytes after it.
pub(crate) const MIDDLE_LENGTH_BITS: usize = 31;

/// Largest length in a far instruction's first byte.
pub(crate) const FAR_LENGTH_BITS: usize = 7;

/// Most literals a match instruction can count; a longer run has its own instruction.
pub(crate) const TRAILING_LITERALS_MAX: usize = 3;

/// Added to the length in a literal run's instruction.
pub(crate) const RUN_LENGTH_BASE: usize = 3;

/// Largest length in a literal run's first byte.
pub(crate) const RUN_LENGTH_BITS: usize = 15;

/// Added to the length of the opening literals of a stream, when one byte can hold it.
pub(crate) const OPENING_RUN_BASE: usize = 17;

/// Most opening literals one byte can hold.
pub(crate) const OPENING_RUN_MAX: usize = u8::MAX as usize - OPENING_RUN_BASE;
