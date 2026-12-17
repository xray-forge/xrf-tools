//! The `.xrfdb` volume, laid out by [`xrf_archive::XrfdbVolumeWriter`]: every size and offset in 64 bits, so a set is
//! one volume unless a cap is asked for.

mod xrfdb_entry;
mod xrfdb_set_format;
mod xrfdb_volume;

use xrfdb_entry::XrfdbEntry;
pub(crate) use xrfdb_set_format::XrfdbSetFormat;
use xrfdb_volume::XrfdbVolume;
