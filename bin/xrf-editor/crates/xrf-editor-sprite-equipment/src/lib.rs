#![doc = include_str!("../README.md")]

mod commands;
mod draft;
pub mod ipc;
mod items;
mod picture;
pub mod plugin;
mod request;
mod routes;
mod sprite;
#[cfg(test)]
mod tests;

pub use draft::{
  EquipmentDraftEntry, EquipmentSheetDraft, EquipmentSheetDraftMetadata, EquipmentSheetDrafting, EquipmentSheetDrafts,
};
pub use items::{EquipmentItemFailure, EquipmentItemsRead, EquipmentItemsSaved};
pub use picture::{
  EquipmentItemPaste, EquipmentPastedPicture, EquipmentPastedPictureMetadata, EquipmentPastedPictures,
  EquipmentPictureSource,
};
pub use sprite::{
  EQUIPMENT_CONFIG_LOGICAL_PATH, EquipmentSheetLocation, EquipmentSheetSource, EquipmentSpriteDocument,
  EquipmentSpriteDocuments, EquipmentSpriteMetadata, EquipmentSpriteOpen,
};
