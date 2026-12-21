//! The sun: its sprites and flares, and the extended engine's table of where it stands.

pub(crate) mod lens_flare;
pub(crate) mod lens_flare_key;
pub(crate) mod sun_position;
pub(crate) mod sun_position_key;
pub(crate) mod sun_table;

pub use crate::definition::sun::lens_flare::LensFlare;
pub use crate::definition::sun::lens_flare_key::LensFlareKey;
pub use crate::definition::sun::sun_position::SunPosition;
pub use crate::definition::sun::sun_position_key::SunPositionKey;
pub use crate::definition::sun::sun_table::SunTable;
