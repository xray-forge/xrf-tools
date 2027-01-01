use crate::scene::static_scene::surface::static_surface_slots::StaticSurfaceSlots;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;

/// Surface of spawned models, held while any part of a model uses it.
#[derive(Debug)]
pub(crate) struct StaticModelSurface {
  /// Use of the surface in drawing; `None` for one that is never drawn.
  pub usage: Option<StaticSurfaceUse>,
  pub slots: StaticSurfaceSlots,
  /// Number of model parts that use it.
  pub parts: u32,
}
