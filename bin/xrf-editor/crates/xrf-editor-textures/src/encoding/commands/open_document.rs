use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::content::ContentStore;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionOpening;

use crate::encoding::{TextureDocument, TextureDocumentOpened, TextureDocuments, TexturesOpenDocumentRequest};

/// Opens a document of one texture, which keeps its comparison results until the editor closes it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "open_document")]
pub(crate) async fn textures_open_document(
  request: TexturesOpenDocumentRequest,
  documents: State<'_, TextureDocuments>,
  assets: State<'_, AssetMountState>,
  store: State<'_, ContentStore>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<TextureDocumentOpened> {
  log::info!("Opening texture document: {}", request.source.label());

  let opening: SessionOpening<TextureDocument> = documents.begin_open(request.session_id)?;
  let assets: AssetMountState = AssetMountState::clone(&assets);
  let store: ContentStore = ContentStore::clone(&store);
  let document: TextureDocument = execution
    .run_blocking("Opening texture document", move || {
      TextureDocument::open(&request, &assets, &store)
    })
    .await??;

  Ok(TextureDocumentOpened {
    session_id: opening.commit(document)?.session_id,
  })
}
