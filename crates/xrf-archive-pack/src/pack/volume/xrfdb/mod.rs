//! The `.xrfdb` volume format, written by [`xrf_archive::XrfdbVolumeWriter`]. Its sizes and offsets are 64-bit, so a
//! set is one volume unless a cap is set.

mod xrfdb_entry;
mod xrfdb_set_format;
mod xrfdb_volume;

use xrfdb_entry::XrfdbEntry;
pub(crate) use xrfdb_set_format::XrfdbSetFormat;
use xrfdb_volume::XrfdbVolume;
