use xrf_editor_core::session::Sessions;

use crate::sprite::EquipmentSpriteDocument;

/// The sheets open, each held by the tool that opened it; a reload is a handle of its own, which replaces the one it
/// reloaded once it commits.
pub type EquipmentSpriteDocuments = Sessions<EquipmentSpriteDocument>;
