use xrf_renderer_contract::RenderModel;
use xrf_renderer_core::ProxyHandle;

/// Geometry a bottom-level structure is built from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum TraceStructure {
  /// Baked sections of a sector, by the sector's index.
  Baked(u32),
  /// Instanced mesh of a sector, by the sector's and the mesh's index.
  Group(u32, usize),
  Model(ProxyHandle<RenderModel>),
}
