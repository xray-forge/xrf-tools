use xrf_error::XrfResult;

use crate::scene::level::load::level_placed_sector::LevelPlacedSector;
use crate::scene::static_scene::item::sector::static_staged_records::StaticStagedRecords;

/// Placed sector whose records a loader thread staged, or the error that stopped it.
pub(crate) struct LevelWrittenSector {
  pub sector: LevelPlacedSector,
  pub staged: XrfResult<Option<StaticStagedRecords>>,
}
