use crate::feature::scene::grass::grass_pass::GrassPass;
use crate::feature::scene::grass::level::grass_level::GrassLevel;

/// Source of a view's grass: the grass pass, and the level's grass, `None` before it streams in.
#[derive(Clone, Copy)]
pub(crate) struct GrassSource<'a> {
  pub pass: &'a GrassPass,
  pub level: Option<&'a GrassLevel>,
}
