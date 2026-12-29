use xrf_game_objects::ObjectId;
use xrf_renderer_contract::RenderSpawnGroup;

/// Group of a placed object that a view may hide: one a new game releases, or an artefact hidden until a detector
/// reveals it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameSpawnMark {
  pub(crate) id: ObjectId,
  pub(crate) group: RenderSpawnGroup,
}
