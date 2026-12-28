//! The engine's volume format, written by [`xray_archive::DbVolumeWriter`] with entries LZO-compressed as xrCompress
//! decides.

mod db_entry;
mod db_set_format;
mod db_volume;

use db_entry::DbEntry;
pub(crate) use db_set_format::DbSetFormat;
use db_volume::DbVolume;
