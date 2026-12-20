use std::sync::Arc;

use xrf_geometry::BvhTracer;

/// A level's collision form as its readers share it: the tracer over its faces, and each face's game material id, by
/// the index the tracer names it by. Sound reads the materials beside the tracer without reading the form again.
pub struct LevelCollision {
  pub tracer: Arc<BvhTracer>,
  /// Each face's game material id (`SGameMtl::ID`), in the form's order.
  pub materials: Vec<u16>,
}
