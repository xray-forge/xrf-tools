use std::sync::Arc;

/// Model of an object: its visual, posed by a cycle or animated by its host. One visual in two poses is two models.
///
/// Equal visuals compare by pointer before text, so share one `Arc` per visual.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct WorldObjectModel {
  /// Visual name, as [`crate::WorldLevelSource::read_spawn_models`] reads it.
  pub visual: Arc<str>,
  /// Cycle whose first frame poses the visual; `None` for `idle`.
  pub pose: Option<Arc<str>>,
  /// Whether the object plays the cycles its provider names ([`crate::WorldObjectFrame::cycles`]) instead of standing
  /// in the first frame of `pose`.
  pub is_animated: bool,
}
