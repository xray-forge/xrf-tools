use xray_spawn::AlifeClass;
use xrf_game_objects::ObjectId;
use xrf_level_presentation::LevelSpawnCategory;
use xrf_renderer_contract::RenderSpawnGroup;

/// Level viewer group of a spawned object whose packet or config differs from its class's group.
///
/// This is an object a new game releases, an artefact hidden until a detector reveals it, or a hanging lamp the packet
/// spawns on R2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameSpawnMark {
  pub(crate) id: ObjectId,
  pub(crate) group: RenderSpawnGroup,
}

impl GameSpawnMark {
  /// Returns the mark of `id`, whose packet puts it in `group`, or `None` when that is the group of `class`.
  pub(crate) fn of_group(id: ObjectId, group: RenderSpawnGroup, class: &AlifeClass) -> Option<Self> {
    (Some(group) != Self::get_plain_group(class)).then_some(Self { id, group })
  }

  /// Returns the group of `class` alone, neither released nor hidden, or `None` for a class the viewer does not draw.
  pub(crate) fn get_plain_group(class: &AlifeClass) -> Option<RenderSpawnGroup> {
    Some(RenderSpawnGroup {
      category: LevelSpawnCategory::of_class(class)?.into(),
      is_released: false,
      is_detector_hidden: false,
    })
  }
}
