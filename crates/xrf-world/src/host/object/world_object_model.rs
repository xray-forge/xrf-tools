use std::sync::Arc;

/// Model of an object: its visual, posed by a cycle or animated by its host. One visual in two poses is two models.
///
/// Equal visuals compare by pointer before text, so share one `Arc` per visual.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct WorldObjectModel {
  /// Visual name, as [`crate::WorldSceneSource::read_spawn_models`] reads it.
  pub visual: Arc<str>,
  /// Cycle whose first frame poses the visual; `None` for `idle`.
  pub pose: Option<Arc<str>>,
  /// Whether the model keeps its skeleton, so that its provider can play cycles on it
  /// ([`crate::WorldObjectFrame::cycles`]), hide its bones and attach objects to them. Without a cycle it stands in the
  /// bind pose. Any other model stands in the first frame of `pose`, with no bones left.
  pub is_animated: bool,
}
