//! The LZ4 block format. A block is a run of sequences, each a token, literals and a match: the token's high four bits
//! count the literals and its low four the match, a full nibble going on in the bytes after it. The last sequence is
//! literals alone.

/// Shortest match, which a token counts from.
pub(crate) const MATCH_LENGTH_MIN: usize = 4;

/// Furthest back a match may lie, all its two bytes can say.
pub(crate) const DISTANCE_MAX: usize = 0xffff;

/// Largest length a token's four bits hold; from it on, the bytes after it add theirs, 255 meaning that one more
/// follows.
pub(crate) const TOKEN_LENGTH_MAX: usize = 15;

/// Bytes a block must end with as literals.
pub(crate) const LAST_LITERALS_MIN: usize = 5;

/// How far before a block's end its last match must start.
pub(crate) const LAST_MATCH_MARGIN: usize = 12;
