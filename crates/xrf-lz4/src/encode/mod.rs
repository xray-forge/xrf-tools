//! Writing an LZ4 block: finding the matches worth taking and laying out their sequences.

pub(crate) mod lz4_encoder;
pub(crate) mod lz4_match;
pub(crate) mod sequence_writer;

pub use crate::encode::lz4_encoder::Lz4Encoder;
pub(crate) use crate::encode::lz4_match::Lz4Match;
pub(crate) use crate::encode::sequence_writer::SequenceWriter;
