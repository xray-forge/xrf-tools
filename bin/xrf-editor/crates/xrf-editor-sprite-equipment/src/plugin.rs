use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime};
use xrf_editor_core::content::ContentStore;
use xrf_editor_core::session::SessionScopes;

use crate::draft::EquipmentSheetDrafts;
use crate::picture::EquipmentPastedPictures;
use crate::sprite::EquipmentSpriteDocuments;

/// The `sprite-equipment` plugin: equipment sheets opened, previewed, reloaded, made from their items and packed.
pub struct SpriteEquipmentPlugin;

impl SpriteEquipmentPlugin {
  /// The plugin, its sprites managed as it sets up.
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
