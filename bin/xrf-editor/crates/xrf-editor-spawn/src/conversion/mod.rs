//! Jobs that pack a directory of chunks into a spawn file and unpack a file into a directory.

mod spawn_conversion;
mod spawn_conversion_result;

pub use spawn_conversion::SpawnConversion;
pub use spawn_conversion_result::SpawnConversionResult;
