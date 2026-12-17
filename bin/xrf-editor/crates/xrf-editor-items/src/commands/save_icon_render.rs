use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_icon_renderer::{IconRenderConfig, ItemRenderEdit};
use xrf_item::ItemList;
use xrf_ltx::{LtxResolution, LtxStandardDialect};
use xrf_vfs::XraySearch;

use crate::icon::SavedIconRender;
use crate::request::ItemRequest;

/// Write how an item's icon is drawn into the configs declaring it, every other line of them as it was. Refused where
/// they lie in an archive, or are patched by DLTX files, which would have to be written instead.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_icon_render")]
pub(crate) async fn items_save_icon_render(
  item: ItemRequest,
  render: IconRenderConfig,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SavedIconRender> {
  if item.is_dltx {
    return Err(String::from(
      "The configs are patched by DLTX files, where saving how an item is drawn is not supported",
    ));
  }

  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Saving how an item's icon is drawn", move || {
      let search: XraySearch = assets.search_fresh(&item.roots)?;
      let configs: LtxResolution =
        ItemList::explain_configs(&search, item.roots.describe(), Arc::new(LtxStandardDialect))?;
      let edit: ItemRenderEdit = ItemRenderEdit::plan(&configs, &search, &item.section, &render)?;

      assets.commit(&edit.transaction)?;
      log::info!(
        "Saved how '{}' is drawn: [{}] of {}",
        item.section,
        edit.section,
        edit.path
      );

      Ok(SavedIconRender {
        section: edit.section,
        path: edit.path,
      })
    })
    .await?
}
