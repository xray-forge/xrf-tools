use crate::feature::lighting::lights::asks::light_asks::LightAsks;

/// Requests of a view to its scene for this frame: the lights it sees and keeps ready.
///
/// Made in `SceneView::prepare`, settled for all views at once in `LevelScene::settle`, then read in
/// `SceneView::finish_prepare`.
pub(crate) struct SceneAsks {
  pub lights: LightAsks,
}
