//! The `.xrfdb` volume layout, read and written: the header, the file list at the volume's end, and payloads cut into
//! blocks. The crate's README draws it.

mod payload;
mod table;
#[cfg(test)]
mod tests;
mod xrfdb_constants;
mod xrfdb_header;
mod xrfdb_volume_reader;
mod xrfdb_volume_writer;

pub use payload::{XrfdbEncoder, XrfdbPayload, XrfdbPayloadLocation};
pub(crate) use xrfdb_constants::XRFDB_MAGIC;
pub(crate) use xrfdb_volume_reader::XrfdbVolumeReader;
pub use xrfdb_volume_writer::XrfdbVolumeWriter;
