use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::content::ContentStore;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionOpening, SessionSnapshot};
use xrf_editor_render::{Renderer, WorldState};
use xrf_icon_renderer::{IconQuality, IconRenderer, ItemRenders, ItemTree};

use crate::draft::{EquipmentSheetDraft, EquipmentSheetDraftMetadata, EquipmentSheetDrafts};
use crate::request::SpriteEquipmentRedrawRequest;
use crate::sprite::{EquipmentSpriteDocuments, EquipmentSpriteOpen};

/// Draw items of a draft again as their configs now say or as they are not yet saved, and every other drawn with them,
/// with every item laid and picked as the request says, held as a draft of its own; nothing is written. A slot composed
/// before as it now would be is taken from the content store rather than drawn.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "redraw_draft")]
pub(crate) async fn sprite_equipment_redraw_draft(
  assets: State<'_, AssetMountState>,
  documents: State<'_, EquipmentSpriteDocuments>,
  drafts: State<'_, EquipmentSheetDrafts>,
  execution: State<'_, ExecutionState>,
  renderer: State<'_, Renderer>,
  world: State<'_, WorldState>,
  request: SpriteEquipmentRedrawRequest,
) -> TauriResult<EquipmentSheetDraftMetadata> {
  let draft: Arc<SessionSnapshot<EquipmentSheetDraft>> = drafts.require(request.draft_id)?;
  let open: EquipmentSpriteOpen = documents.require(draft.metadata.sheet_id)?.metadata.open.clone();
  let opening: SessionOpening<EquipmentSheetDraft> = drafts.begin_open(request.session_id)?;
  let store: ContentStore = ContentStore::clone(drafts.get_store());
  let assets: AssetMountState = AssetMountState::clone(&assets);
  let renderer: Renderer = Renderer::clone(&renderer);
  let world: WorldState = WorldState::clone(&world);

  execution
    .run_waiting("Drawing an item of an equipment sheet again", move || {
      let tree: ItemTree = open.read_items(&assets)?;
      let mut icons: IconRenderer = renderer.attach_icons(&world, tree.files.get_search())?;
      let renders: ItemRenders<'_> =
        ItemRenders::of_configs(&tree, IconQuality::of_density(draft.metadata.density)).with_unsaved(&request.unsaved);
      let redrawn: EquipmentSheetDraft =
        draft.redraw(&store, &renders, &request.sections, request.edits, &mut icons)?;
      let metadata: EquipmentSheetDraftMetadata = redrawn.metadata.clone();

      opening.commit(redrawn)?;

      Ok(metadata)
    })
    .await?
}
