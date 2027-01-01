use crate::feature::tracing::view_tlas::traced_scene::TracedScene;

/// Tracing the bitmask search works with: the scene's trace, once built, and whether the indirect light is traced in
/// the search's place.
#[derive(Clone, Copy)]
pub(crate) struct BitmaskTracing<'a> {
  pub traced: Option<TracedScene<'a>>,
  pub is_light_traced: bool,
}
