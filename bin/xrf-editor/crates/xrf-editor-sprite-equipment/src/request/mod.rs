//! What the sprite equipment commands and routes taking more than a few arguments were asked to do.

mod sprite_equipment_compose_request;
mod sprite_equipment_copy_request;
mod sprite_equipment_open_request;
mod sprite_equipment_pack_request;
mod sprite_equipment_paste_request;
mod sprite_equipment_read_draft_image_request;
mod sprite_equipment_read_pasted_picture_request;
mod sprite_equipment_read_preview_request;
mod sprite_equipment_redraw_request;
mod sprite_equipment_save_as_request;
mod sprite_equipment_save_request;

pub(crate) use sprite_equipment_compose_request::SpriteEquipmentComposeRequest;
pub(crate) use sprite_equipment_copy_request::SpriteEquipmentCopyRequest;
pub(crate) use sprite_equipment_open_request::SpriteEquipmentOpenRequest;
pub(crate) use sprite_equipment_pack_request::SpriteEquipmentPackRequest;
pub(crate) use sprite_equipment_paste_request::SpriteEquipmentPasteRequest;
pub(crate) use sprite_equipment_read_draft_image_request::SpriteEquipmentReadDraftImageRequest;
pub(crate) use sprite_equipment_read_pasted_picture_request::SpriteEquipmentReadPastedPictureRequest;
pub(crate) use sprite_equipment_read_preview_request::SpriteEquipmentReadPreviewRequest;
pub(crate) use sprite_equipment_redraw_request::SpriteEquipmentRedrawRequest;
pub(crate) use sprite_equipment_save_as_request::SpriteEquipmentSaveAsRequest;
pub(crate) use sprite_equipment_save_request::SpriteEquipmentSaveRequest;
