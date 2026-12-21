use xrf_game_objects::ObjectId;

/// What a scene creature wears: its outfit and its helmet, each if any.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SceneWorn {
  pub(crate) outfit: Option<ObjectId>,
  pub(crate) helmet: Option<ObjectId>,
}
