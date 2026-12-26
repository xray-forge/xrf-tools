use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_collections::HashMap;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::content::ContentStore;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobStart};
use xrf_editor_core::session::SessionOpening;
use xrf_editor_render::{Renderer, WorldState};
use xrf_error::XrfError;
use xrf_icon_renderer::{IconQuality, IconRenderConfig, IconRenderer, ItemRenders, ItemTree};
use xrf_job::{JobOutcome, JobProgress};
use xrf_sprite::EquipmentSlotEdits;

use crate::draft::{EquipmentSheetDraft, EquipmentSheetDraftMetadata, EquipmentSheetDrafting, EquipmentSheetDrafts};
use crate::ipc::sprite_equipment::SPRITE_EQUIPMENT_JOB_COMPOSE;
use crate::request::SpriteEquipmentComposeRequest;
use crate::sprite::{EquipmentSpriteDocuments, EquipmentSpriteOpen};

/// Composes a new sheet from the items of an open one, rendering their models, and holds it as a draft.
///
/// Nothing is written, and a cancelled run leaves no draft.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "compose_sprite")]
#[expect(
  clippy::too_many_arguments,
  reason = "Tauri injects each managed state as an argument of its own"
)]
pub(crate) async fn sprite_equipment_compose_sprite(
  assets: State<'_, AssetMountState>,
  documents: State<'_, EquipmentSpriteDocuments>,
  drafts: State<'_, EquipmentSheetDrafts>,
  execution: State<'_, ExecutionState>,
  registry: State<'_, Arc<JobRegistry>>,
  renderer: State<'_, Renderer>,
  world: State<'_, WorldState>,
  request: SpriteEquipmentComposeRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
) -> TauriResult<EquipmentSheetDrafting> {
  let SpriteEquipmentComposeRequest {
    session_id,
    sheet_id,
    density,
    ..
  } = request;
  let unsaved: HashMap<String, IconRenderConfig> = request.unsaved.clone();
  let edits: EquipmentSlotEdits = request.edits.clone();

  // Both refusals come before the job starts, so a refused sheet never shows as a failed job.
  let open: EquipmentSpriteOpen = documents.require(sheet_id)?.metadata.open.clone();
  let opening: SessionOpening<EquipmentSheetDraft> = drafts.begin_open(session_id)?;
  let start: JobStart = JobStart::new(job_id, SPRITE_EQUIPMENT_JOB_COMPOSE)
    .with_request(&request)
    .with_kind_exclusion()
    .with_progress(progress);
  let assets: AssetMountState = AssetMountState::clone(&assets);
  let renderer: Renderer = Renderer::clone(&renderer);
  let store: ContentStore = ContentStore::clone(drafts.get_store());
  let world: WorldState = WorldState::clone(&world);

  log::info!(
    "Making equipment sheet '{}' from its items, {density} pixels a cell",
    open.sheet.label()
  );

  registry
    .run_waiting(
      &execution,
      start,
      move |job| -> TauriResult<EquipmentSheetDrafting> {
        let tree: ItemTree = open.read_items(&assets)?;
        let mut icons: IconRenderer = renderer.attach_icons(&world, tree.files.get_search())?;
        let renders: ItemRenders<'_> =
          ItemRenders::of_configs(&tree, IconQuality::of_density(density.get())).with_unsaved(&unsaved);
        let composed = EquipmentSheetDraft::compose(&store, sheet_id, &renders, edits, &mut icons, job);
        let draft: EquipmentSheetDraft = match composed {
          Ok(draft) => draft,
          Err(XrfError::Cancelled { .. }) => {
            return Ok(EquipmentSheetDrafting {
              session_id: None,
              outcome: JobOutcome::Cancelled,
              draft: None,
            });
          }
          Err(error) => return Err(error.to_string()),
        };
        let metadata: EquipmentSheetDraftMetadata = draft.metadata.clone();

        opening.commit(draft)?;
        log::info!(
          "Made an equipment sheet of {} slots, {}x{}",
          metadata.entries.len(),
          metadata.width,
          metadata.height
        );

        Ok(EquipmentSheetDrafting {
          session_id: Some(session_id),
          outcome: JobOutcome::Completed,
          draft: Some(metadata),
        })
      },
      |drafting| drafting.outcome,
    )
    .await
}
