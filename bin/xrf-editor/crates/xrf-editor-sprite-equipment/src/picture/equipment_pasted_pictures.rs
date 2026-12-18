use xrf_editor_core::session::Sessions;

use crate::picture::EquipmentPastedPicture;

/// The pictures pasted and held, each by the tool that pasted it.
pub type EquipmentPastedPictures = Sessions<EquipmentPastedPicture>;
