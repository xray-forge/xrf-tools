use xrf_error::XrfResult;
use xrf_renderer_contract::RenderSector;
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::StagingReservation;

use crate::scene::static_scene::item::static_staged_sector::StaticStagedSector;

/// A sector a loader thread staged for its scene (`LevelSectorStaging`), or why it could not.
pub(crate) struct LevelStagedSector {
  pub handle: ProxyHandle<RenderSector>,
  /// The bytes of its pack, counted in the staging backlog until it is taken.
  pub bytes: u64,
  pub staged: XrfResult<StaticStagedSector>,
  /// Its staging buffer's bytes, held against the loads' staging budget until the scene takes it in.
  pub reservation: StagingReservation,
}
