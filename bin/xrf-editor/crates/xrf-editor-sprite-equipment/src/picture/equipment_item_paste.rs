use std::sync::Arc;

use serde::Deserialize;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::SessionId;
use xrf_sprite::EquipmentItemPicture;

use crate::picture::EquipmentPastedPictures;

/// A picture pasted over the slot an item lies in, which a save paints wherever the item lies.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentItemPaste {
  pub section: String,
  /// The pasted picture held.
  pub picture_id: SessionId,
}

impl EquipmentItemPaste {
  /// The picture it gives its item, as `pictures` hold it.
  ///
  /// # Errors
  ///
  /// Returns an error when they hold none of that id.
  pub fn to_picture(&self, pictures: &EquipmentPastedPictures) -> TauriResult<EquipmentItemPicture> {
    Ok(EquipmentItemPicture {
      section: self.section.clone(),
      image: Arc::clone(&pictures.require(self.picture_id)?.image),
    })
  }

  /// The pictures `pastes` give their items, in order.
  ///
  /// # Errors
  ///
  /// As [`Self::to_picture`].
  pub fn list_pictures(pastes: &[Self], pictures: &EquipmentPastedPictures) -> TauriResult<Vec<EquipmentItemPicture>> {
    pastes.iter().map(|paste| paste.to_picture(pictures)).collect()
  }
}
