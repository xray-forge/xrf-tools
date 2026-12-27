use xrf_renderer_contract::RenderSector;
use xrf_renderer_core::{ProxyHandle, StagingBuffer};
use xrf_streaming::StagingReservation;

use crate::scene::static_scene::item::sector::static_placed_sector::StaticPlacedSector;
use crate::scene::static_scene::trace::static_trace::trace_structures::TraceStructures;

/// Sector with its ranges allocated, sent to a loader thread to stage its records (`LevelSectorStaging::place`).
pub(crate) struct LevelPlacedSector {
  pub handle: ProxyHandle<RenderSector>,
  /// Pack bytes, counted in the staging backlog until the sector is taken.
  pub bytes: u64,
  pub placed: StaticPlacedSector,
  /// Staging buffer of its geometry, `None` for a sector without any.
  pub geometry: Option<StagingBuffer>,
  /// Its acceleration structures, not built yet; `None` where the scene is not traced.
  pub structures: Option<TraceStructures>,
  /// Reservation of the geometry's staging bytes in the loads' budget, held until the scene adds the sector.
  pub reservation: StagingReservation,
}
