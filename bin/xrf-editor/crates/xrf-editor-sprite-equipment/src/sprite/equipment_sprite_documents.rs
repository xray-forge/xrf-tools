use xrf_editor_core::session::Sessions;

use crate::sprite::EquipmentSpriteDocument;

/// Open sheets, each owned by the tool that opened it.
///
/// A reload uses a new handle, which replaces the reloaded one once it commits.
pub type EquipmentSpriteDocuments = Sessions<EquipmentSpriteDocument>;
