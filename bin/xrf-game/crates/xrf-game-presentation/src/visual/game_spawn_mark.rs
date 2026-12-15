use xrf_game_objects::ObjectId;
use xrf_level_presentation::LevelSpawnCategory;
use xrf_renderer_contract::RenderSpawnGroup;
use xrf_spawn::AlifeClass;

/// What a spawn-placed object's packet says of how it is shown that its class cannot: the level viewer group it stands
/// in when that is not its class's plain group, because a new game releases it, its artefact section hides it until a
/// detector reveals it, or it is a hanging lamp the packet spawns on R2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameSpawnMark {
  pub(crate) id: ObjectId,
  pub(crate) group: RenderSpawnGroup,
}

impl GameSpawnMark {
  /// Returns the mark of `id`, of `class`, whose packet stands it in `group`; `None` when its class says as much.
  pub(crate) fn of_group(id: ObjectId, group: RenderSpawnGroup, class: &AlifeClass) -> Option<Self> {
    (Some(group) != Self::get_plain_group(class)).then_some(Self { id, group })
  }

  /// Returns the group an object of `class` stands in by its class alone: its category, neither released nor hidden
  /// until detected; `None` for a class the viewer does not draw.
  pub(crate) fn get_plain_group(class: &AlifeClass) -> Option<RenderSpawnGroup> {
    Some(RenderSpawnGroup {
      category: LevelSpawnCategory::of_class(class)?.into(),
      is_released: false,
      is_detector_hidden: false,
    })
  }
}
