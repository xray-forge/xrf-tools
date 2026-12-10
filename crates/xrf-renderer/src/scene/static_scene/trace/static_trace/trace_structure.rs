use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;

/// What a bottom-level structure is built over.
#[derive(Clone, Copy, Debug)]
pub(super) enum TraceStructure {
  /// A sector's baked sections, by the sector's index.
  Baked(u32),
  /// One of a sector's instanced meshes, by the sector's index and the mesh's.
  Group(u32, usize),
  Model(ProxyHandle<StaticModelProxy>),
}
