use xrf_renderer_scene::GrassLevel;

use crate::feature::scene::grass::grass_pass::GrassPass;

/// Source of a view's grass: the grass pass, and the level's grass, `None` before it streams in.
#[derive(Clone, Copy)]
pub struct GrassSource<'a> {
  pub pass: &'a GrassPass,
  pub level: Option<&'a GrassLevel>,
}
