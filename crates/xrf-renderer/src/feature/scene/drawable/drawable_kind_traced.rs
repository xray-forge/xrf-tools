use crate::feature::scene::grass::trace::traced_grass::TracedGrass;

/// Bindings of a drawable kind in a view's scene trace, as recorded this frame.
#[derive(Clone, Copy)]
pub(crate) enum DrawableKindTraced {
  /// Grass planting, which covers a terrain hit, and the grass cards near the eye.
  Grass(TracedGrass),
}

impl DrawableKindTraced {
  /// Returns the grass bindings, or `None` for another kind.
  pub(crate) fn get_grass(&self) -> Option<TracedGrass> {
    match *self {
      Self::Grass(grass) => Some(grass),
    }
  }
}
