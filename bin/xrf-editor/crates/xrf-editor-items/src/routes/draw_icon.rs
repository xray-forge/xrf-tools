use bytes::Bytes;
use tauri::{AppHandle, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::transport::TransportResponse;
use xrf_editor_render::{CaptureFile, Renderer, WorldState};
use xrf_icon_renderer::{IconQuality, IconRenderer, ItemTree};

use crate::request::ItemsDrawIconRequest;

/// Draws an item's icon from its model with the given settings, ignoring its configs, as a PNG with coverage in alpha.
///
/// It runs as no job, because one icon takes a moment and the page requests the next after each edit.
pub(crate) async fn items_draw_icon(app: AppHandle, request: ItemsDrawIconRequest) -> TauriResult<TransportResponse> {
  let assets: AssetMountState = AssetMountState::clone(&app.state());
  let renderer: Renderer = Renderer::clone(&app.state());
  let world: WorldState = WorldState::clone(&app.state());
  let png: Vec<u8> = app
    .state::<ExecutionState>()
    .run_waiting("Drawing an item's icon", move || -> TauriResult<Vec<u8>> {
      let ItemsDrawIconRequest { item, render, density } = request;
      let tree: ItemTree = item.read_tree(&assets)?;

      let mut icons: IconRenderer = renderer.attach_icons(&world, tree.files.get_search())?;
      let icon = icons.render_item(
        tree.list.require(&item.section)?,
        &render,
        IconQuality::of_density(density.get()),
        &tree.files,
      )?;

      CaptureFile::encode_png(&icon, "icon")
    })
    .await??;

  Ok(TransportResponse::png(Bytes::from(png)))
}
