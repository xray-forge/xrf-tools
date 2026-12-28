use xrf_renderer_core::{SpanGrowthPlan, UploadContext};

use crate::scene::static_scene::geometry::static_arena::StaticArena;
use crate::scene::static_scene::geometry::static_arena_growth::StaticArenaGrowth;

/// Growth one arena needs for a level's sectors (`StaticGeometry::plan_reserve`).
pub(crate) struct StaticArenaGrowthPlan {
  pub arena: StaticArena,
  pub plan: SpanGrowthPlan,
}

impl StaticArenaGrowthPlan {
  /// Makes the larger buffers on a loader thread.
  pub(crate) fn make(&self, uploads: &UploadContext) -> StaticArenaGrowth {
    StaticArenaGrowth {
      arena: self.arena,
      growth: self.plan.make(uploads),
    }
  }
}
