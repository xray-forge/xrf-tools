use xrf_error::XrfResult;

use crate::scene::level::load::scene_placed_sector::ScenePlacedSector;
use crate::scene::static_scene::item::sector::static_staged_records::StaticStagedRecords;

/// Placed sector whose records a loader thread staged, or the error that stopped it.
pub(crate) struct SceneWrittenSector {
  pub sector: ScenePlacedSector,
  pub staged: XrfResult<StaticStagedRecords>,
}
