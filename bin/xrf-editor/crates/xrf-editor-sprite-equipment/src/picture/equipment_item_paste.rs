use std::sync::Arc;

use serde::Deserialize;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::SessionId;
use xrf_sprite::EquipmentItemPicture;

use crate::picture::EquipmentPastedPictures;

/// Picture pasted over an item's slot, painted by a save wherever the item then lies.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentItemPaste {
  pub section: String,
  /// Handle of the pasted picture.
  pub picture_id: SessionId,
}

impl EquipmentItemPaste {
  /// Returns the picture with its item's section.
  ///
  /// # Errors
  ///
  /// Returns an error when `pictures` has no picture with that handle.
  pub fn to_picture(&self, pictures: &EquipmentPastedPictures) -> TauriResult<EquipmentItemPicture> {
    Ok(EquipmentItemPicture {
      section: self.section.clone(),
      image: Arc::clone(&pictures.require(self.picture_id)?.image),
    })
  }

  /// Returns the pictures of `pastes`, in order.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::to_picture`].
  pub fn list_pictures(pastes: &[Self], pictures: &EquipmentPastedPictures) -> TauriResult<Vec<EquipmentItemPicture>> {
    pastes.iter().map(|paste| paste.to_picture(pictures)).collect()
  }
}
