use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};
use xrf_editor_core::content::ContentStore;
use xrf_editor_core::session::SessionScopes;

use crate::draft::EquipmentSheetDrafts;
use crate::picture::EquipmentPastedPictures;
use crate::sprite::EquipmentSpriteDocuments;

/// The `sprite-equipment` plugin: opening, previewing, editing, composing and packing equipment sheets.
pub struct SpriteEquipmentPlugin;

impl SpriteEquipmentPlugin {
  /// Builds the plugin. Its setup manages the open sheets, drafts and pasted pictures.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::sprite_equipment::builder()
      .setup(|application, _| {
        application.manage(EquipmentSpriteDocuments::new(
          "equipment sprite",
          &application.state::<SessionScopes>(),
        ));
        application.manage(EquipmentSheetDrafts::new(
          "equipment sheet draft",
          &application.state::<SessionScopes>(),
          ContentStore::clone(&application.state::<ContentStore>()),
        ));
        application.manage(EquipmentPastedPictures::new(
          "equipment pasted picture",
          &application.state::<SessionScopes>(),
        ));

        Ok(())
      })
      .build()
  }
}
