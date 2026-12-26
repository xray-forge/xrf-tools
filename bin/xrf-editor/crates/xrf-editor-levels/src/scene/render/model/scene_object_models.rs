use xrf_renderer_contract::RenderSpawnModel;

use crate::scene::SceneSurfaceKind;

/// Models compiled from a library object (`SceneObjectCompiler::compile`), one per requested surface kind the object
/// has.
#[derive(Default)]
pub(crate) struct SceneObjectModels {
  models: [Option<RenderSpawnModel>; SceneSurfaceKind::ALL.len()],
}

impl SceneObjectModels {
  /// Stores `model` as the model of `kind`.
  pub(crate) fn insert(&mut self, kind: SceneSurfaceKind, model: RenderSpawnModel) {
    self.models[kind.get_index()] = Some(model);
  }

  /// Takes the model of `kind`, or `None` when the object has no such face, or the model was not requested or already
  /// taken.
  pub(crate) fn take(&mut self, kind: SceneSurfaceKind) -> Option<RenderSpawnModel> {
    self.models[kind.get_index()].take()
  }
}
