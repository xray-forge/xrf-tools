use xrf_editor_core::session::Sessions;

use crate::picture::EquipmentPastedPicture;

/// Open pasted pictures, each owned by the tool that pasted it.
pub type EquipmentPastedPictures = Sessions<EquipmentPastedPicture>;
