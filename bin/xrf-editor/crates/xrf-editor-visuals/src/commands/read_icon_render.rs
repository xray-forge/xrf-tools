use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_icon_renderer::{IconRenderConfig, ModelRest};
use xrf_item::{Item, ItemList};
use xrf_ltx::{LtxResolution, LtxStandardDialect};
use xrf_vfs::{XrayLogicalPath, XrayRoots, XraySearch};

/// How the configs of `roots` draw the icon of the item `section` from a model, as its category is where they keep it
/// from that, read afresh from disk on the pool.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "read_icon_render")]
pub(crate) async fn visuals_read_icon_render(
  roots: XrayRoots,
  section: String,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<IconRenderConfig> {
  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Reading how an icon is drawn", move || {
      let search: XraySearch = assets.search_fresh(&roots)?;
      let configs: Arc<LtxResolution> =
        ItemList::read_configs(&search, roots.describe(), Arc::new(LtxStandardDialect))?;
      let item: Item = ItemList::of_configs(&configs.ltx, &search)?
        .items
        .into_iter()
        .find(|item| item.section == section)
        .ok_or_else(|| format!("The configs declare no item '{section}' with an icon"))?;

      let find_rest = |path: &XrayLogicalPath| ModelRest::find(path, &search);

      Ok(
        IconRenderConfig::read_item(&configs.ltx, &item, &find_rest)?
          .unwrap_or_else(|| IconRenderConfig::of_item(&item, &find_rest)),
      )
    })
    .await?
}
