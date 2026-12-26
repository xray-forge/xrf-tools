use std::sync::Arc;

use xrf_geometry::BvhTracer;

/// Collision tracer of a level and the game material of each face, by the index the tracer names a face by.
pub struct LevelCollision {
  pub tracer: Arc<BvhTracer>,
  /// Game material id of each face (`SGameMtl::ID`), in the form's order.
  pub materials: Vec<u16>,
}
