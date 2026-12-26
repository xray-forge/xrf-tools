use xrf_game_objects::ObjectId;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SceneWorn {
  pub(crate) outfit: Option<ObjectId>,
  pub(crate) helmet: Option<ObjectId>,
}
