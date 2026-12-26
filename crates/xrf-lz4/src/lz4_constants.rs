//! LZ4 block format. A block is a run of sequences, each a token, literals and a match. The token's high four bits
//! count the literals and its low four the match, and a full nibble continues in the bytes after it. The last sequence
//! is only literals.

/// Shortest match, and the base of a token's match length.
pub(crate) const MATCH_LENGTH_MIN: usize = 4;

/// Farthest distance of a match, the most its two bytes can hold.
pub(crate) const DISTANCE_MAX: usize = 0xffff;

/// Largest length a token's four bits hold. From it on, the bytes after it add to the length, and 255 means that one
/// more follows.
pub(crate) const TOKEN_LENGTH_MAX: usize = 15;

/// Bytes a block must end with as literals.
pub(crate) const LAST_LITERALS_MIN: usize = 5;

/// Minimum distance from the start of the last match to the block's end.
pub(crate) const LAST_MATCH_MARGIN: usize = 12;
