use xrf_error::XrfResult;
use xrf_renderer_contract::RenderSector;
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::StagingReservation;

use crate::scene::static_scene::item::sector::static_staged_sector::StaticStagedSector;

/// Sector staged on a loader thread (`LevelSectorStaging`), or the error that stopped it.
pub(crate) struct LevelStagedSector {
  pub handle: ProxyHandle<RenderSector>,
  /// Pack bytes, counted in the staging backlog until the sector is taken.
  pub bytes: u64,
  pub staged: XrfResult<StaticStagedSector>,
  /// Reservation of its staging buffers' bytes in the loads' budget, held until the scene adds the sector.
  pub reservation: StagingReservation,
}
