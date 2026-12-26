use crate::viewport::render_level_hit::RenderLevelHit;

/// Result of a pick, which arrives one or more frames after `frame`, the viewport's frame it was drawn in.
#[derive(Clone, Debug)]
pub struct RenderPick {
  pub frame: u64,
  pub hit: Option<RenderLevelHit>,
}
