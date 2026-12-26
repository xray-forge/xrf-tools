//! Names of the job phases sprite runs report.

/// Phase of an equipment sprite pack, drawing sections into the sheet.
pub const SPRITE_PHASE_PACK_EQUIPMENT: &str = "pack";

/// Phase of an equipment sprite unpack, cutting sections out of the sheet.
pub const SPRITE_PHASE_UNPACK_EQUIPMENT: &str = "unpack";

/// Phase of a description pack, writing each described texture.
pub const SPRITE_PHASE_PACK_DESCRIPTIONS: &str = "pack";

/// Phase of a description unpack, reading each described texture.
pub const SPRITE_PHASE_UNPACK_DESCRIPTIONS: &str = "unpack";

/// Phase of an equipment sheet composition, giving each slot its picture.
pub const SPRITE_PHASE_COMPOSE_EQUIPMENT: &str = "compose";
