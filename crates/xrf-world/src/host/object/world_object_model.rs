use std::sync::Arc;

/// The model an object stands as: its visual, posed by a cycle or animated by its host. One visual in two poses is two
/// models. Equal visuals compare by pointer before text, so sharing one `Arc` per visual is cheap.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct WorldObjectModel {
  /// Visual name, as [`crate::WorldLevelSource::read_spawn_models`] reads it.
  pub visual: Arc<str>,
  /// Cycle whose first frame poses the visual ([`crate::WorldLevelSource::read_spawn_models`]); `None` for `idle`.
  pub pose: Option<Arc<str>>,
  /// Whether it plays the cycles its provider names ([`crate::WorldObjectFrame::cycles`]), its skin kept for the
  /// renderer to pose, rather than standing in `pose`'s first frame.
  pub is_animated: bool,
}
