//! Writing an LZO1X stream: finding the matches worth taking and laying out their instructions.

pub(crate) mod instruction_writer;
pub(crate) mod lzo_encoder;
pub(crate) mod lzo_match;

pub(crate) use crate::encode::instruction_writer::InstructionWriter;
pub use crate::encode::lzo_encoder::LzoEncoder;
pub(crate) use crate::encode::lzo_match::LzoMatch;
