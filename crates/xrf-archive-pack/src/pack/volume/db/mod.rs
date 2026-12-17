//! The engine's own volume, which `xrf_archive::DbVolumeWriter` lays out: entries LZO-compressed as xrCompress
//! decides, and the header and directory rows every volume of a set repeats.

mod db_entry;
mod db_set_format;
mod db_volume;

use db_entry::DbEntry;
pub(crate) use db_set_format::DbSetFormat;
use db_volume::DbVolume;
