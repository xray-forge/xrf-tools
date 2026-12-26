use std::sync::Arc;

use serde::Deserialize;
use tauri::{AppHandle, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_editor_core::transport::TransportResponse;

use crate::encoding::{TextureContent, TextureDocument, TextureDocuments};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesReadContentRequest {
  document_id: SessionId,
  content: TextureContent,
}

/// Serves the content a document could save, an encode or a kept reading, as a PNG.
pub(crate) async fn textures_read_content(
  app: AppHandle,
  request: TexturesReadContentRequest,
) -> TauriResult<TransportResponse> {
  let TexturesReadContentRequest { document_id, content } = request;

  log::info!("Decoding texture content: {content:?}");

  let document: Arc<SessionSnapshot<TextureDocument>> = app.state::<TextureDocuments>().require(document_id)?;
  let png: Vec<u8> = app
    .state::<ExecutionState>()
    .run_blocking("Decoding texture content", move || document.draw(&content))
    .await??;

  log::info!("Serving {} png bytes for texture content {content:?}", png.len());

  Ok(TransportResponse::png(png))
}
