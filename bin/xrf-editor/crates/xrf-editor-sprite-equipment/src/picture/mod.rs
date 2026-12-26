//! Pictures copied from a sheet, and pictures pasted over its slots until a save paints them or the page closes them.

mod copied_picture;
mod equipment_item_paste;
mod equipment_pasted_picture;
mod equipment_pasted_picture_metadata;
mod equipment_pasted_pictures;
mod equipment_picture_source;
mod system_clipboard;

pub(crate) use copied_picture::CopiedPicture;
pub use equipment_item_paste::EquipmentItemPaste;
pub use equipment_pasted_picture::EquipmentPastedPicture;
pub use equipment_pasted_picture_metadata::EquipmentPastedPictureMetadata;
pub use equipment_pasted_pictures::EquipmentPastedPictures;
pub use equipment_picture_source::EquipmentPictureSource;
pub(crate) use system_clipboard::SystemClipboard;
