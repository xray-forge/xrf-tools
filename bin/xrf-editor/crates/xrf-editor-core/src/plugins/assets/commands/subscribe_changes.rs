use tauri::State;
use tauri::ipc::Channel;

use crate::assets::{AssetChangeEvent, AssetMountState};

/// Sends every later commit to `changes`: the new project revision and its effect on each open session.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "subscribe_changes")]
pub(crate) fn assets_subscribe_changes(assets: State<'_, AssetMountState>, changes: Channel<AssetChangeEvent>) {
  log::info!("Subscribing to asset changes");

  assets.listen(changes);
}
