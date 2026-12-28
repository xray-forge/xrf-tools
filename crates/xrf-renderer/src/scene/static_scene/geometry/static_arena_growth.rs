use xrf_renderer_core::SpanGrowth;

use crate::scene::static_scene::geometry::static_arena::StaticArena;

/// Larger buffers made for one arena, for the geometry to adopt.
pub(crate) struct StaticArenaGrowth {
  pub arena: StaticArena,
  pub growth: SpanGrowth,
}
