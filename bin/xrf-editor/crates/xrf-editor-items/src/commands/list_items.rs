use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_item::ItemList;
use xrf_ltx::LtxStandardDialect;
use xrf_vfs::XrayRoots;

/// Every item the configs of `roots` declare, read afresh from disk on the pool.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list_items")]
pub(crate) async fn items_list_items(
  roots: XrayRoots,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<ItemList> {
  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Listing items", move || {
      let list: ItemList = ItemList::read(
        &assets.search_fresh(&roots)?,
        roots.describe(),
        Arc::new(LtxStandardDialect),
      )?;

      log::info!("Listed {} item(s) of {}", list.items.len(), roots.describe());

      Ok(list)
    })
    .await?
}
