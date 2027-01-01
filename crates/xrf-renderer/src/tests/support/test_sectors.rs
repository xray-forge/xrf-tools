use xrf_error::XrfResult;
use xrf_material::Material;
use xrf_renderer_contract::RenderSector;
use xrf_renderer_core::{ProxyHandle, UploadContext};

use crate::scene::static_scene::item::sector::static_placed_sector::StaticPlacedSector;
use crate::scene::static_scene::item::sector::static_sector_records::StaticSectorRecords;
use crate::scene::static_scene::item::sector::static_staged_records::StaticStagedRecords;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;

/// Adds a sector of a level with these `materials` at once, writing its records on this thread.
pub(crate) fn add_sector(
  scene: &mut StaticScene,
  context: &mut StaticItemContext<'_>,
  materials: &[Material],
  handle: ProxyHandle<RenderSector>,
  records: StaticSectorRecords,
) -> XrfResult {
  let mut placed: StaticPlacedSector = scene.place_sector(context, materials, records)?;
  let staged: XrfResult<StaticStagedRecords> = placed.stage(&UploadContext::new(context.device));

  scene.add_sector(context.encoder, handle, placed, staged)
}
