use serde::Deserialize;
use tauri::{AppHandle, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetSource, AssetTextureImage};
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::transport::TransportResponse;
use xrf_vfs::XrayRoots;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesReadTexelsRequest {
  roots: XrayRoots,
  source: AssetSource,
}

/// Serves the top level of a texture as raw texels, regardless of its format.
///
/// The body is the width and height as little-endian `u32`s, then four bytes a texel in row order, exactly as decoded.
/// An encoded picture would be premultiplied or converted by the webview. A standalone file is read from disk without
/// mounting anything.
pub(crate) async fn textures_read_texels(
  app: AppHandle,
  request: TexturesReadTexelsRequest,
) -> TauriResult<TransportResponse> {
  let TexturesReadTexelsRequest { roots, source } = request;

  log::info!("Reading texels: {}", source.label());

  let assets: AssetMountState = AssetMountState::clone(&app.state::<AssetMountState>());
  let texels: Vec<u8> = app
    .state::<ExecutionState>()
    .run_blocking("Reading texels", move || {
      source
        .read_in(&assets, &roots)
        .and_then(|bytes| AssetTextureImage::decode_texels(&bytes))
        .map_err(|error| format!("Failed to read the texels of '{}': {error}", source.label()))
    })
    .await??;

  Ok(TransportResponse::octets(texels))
}
