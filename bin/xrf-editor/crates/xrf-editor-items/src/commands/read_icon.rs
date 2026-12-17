use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_icon_renderer::ItemIconSettings;

use crate::request::ItemRequest;

/// An item and how its icon is drawn from a model, read afresh from disk on the pool.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "read_icon")]
pub(crate) async fn items_read_icon(
  item: ItemRequest,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<ItemIconSettings> {
  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Reading how an item's icon is drawn", move || {
      assets.search_fresh(&item.roots)?;

      item.read_tree(&assets)?.read_icon(&item.section).map_err(String::from)
    })
    .await?
}
