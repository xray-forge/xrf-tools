//! The LZO1X instruction set. An instruction copies a match, then the up to three literals its lowest two bits count,
//! or a longer run of literals. What its first byte means follows from its value and from the literals before it.

/// First byte of a match of 3 to 8 bytes at most [`NEAR_DISTANCE_MAX`] back (`M2`), or above.
pub(crate) const NEAR_MARKER: u8 = 0x40;

/// First byte of a match at most [`MIDDLE_DISTANCE_MAX`] back (`M3`), or above.
pub(crate) const MIDDLE_MARKER: u8 = 0x20;

/// First byte of a match up to [`FAR_DISTANCE_MAX`] back (`M4`), or above; also the one that ends a stream.
pub(crate) const FAR_MARKER: u8 = 0x10;

/// The instruction ending every stream: a far match of three bytes from no distance.
pub(crate) const END_OF_STREAM: [u8; 3] = [FAR_MARKER | 1, 0, 0];

pub(crate) const NEAR_DISTANCE_MAX: usize = 0x800;
pub(crate) const MIDDLE_DISTANCE_MAX: usize = 0x4000;
pub(crate) const FAR_DISTANCE_MAX: usize = 0xbfff;

/// Furthest a three-byte match that follows a run of literals may lie, from just past [`NEAR_DISTANCE_MAX`] (`M1`).
pub(crate) const AFTER_RUN_DISTANCE_MAX: usize = NEAR_DISTANCE_MAX + 0x400;

/// Longest near match.
pub(crate) const NEAR_LENGTH_MAX: usize = 8;

/// Added to every length a middle or far instruction holds.
pub(crate) const LENGTH_BASE: usize = 2;

/// Largest length a middle instruction's first byte holds; longer ones go on in the bytes after it.
pub(crate) const MIDDLE_LENGTH_BITS: usize = 31;

/// Largest length a far instruction's first byte holds.
pub(crate) const FAR_LENGTH_BITS: usize = 7;

/// Literals a match instruction itself can count; a run of more has its own instruction.
pub(crate) const TRAILING_LITERALS_MAX: usize = 3;

/// Added to the length a literal run's instruction holds.
pub(crate) const RUN_LENGTH_BASE: usize = 3;

/// Largest length a literal run's first byte holds.
pub(crate) const RUN_LENGTH_BITS: usize = 15;

/// Added to the length of the literals a stream opens with, where one byte can hold it.
pub(crate) const OPENING_RUN_BASE: usize = 17;

/// The most literals such a byte holds.
pub(crate) const OPENING_RUN_MAX: usize = u8::MAX as usize - OPENING_RUN_BASE;
