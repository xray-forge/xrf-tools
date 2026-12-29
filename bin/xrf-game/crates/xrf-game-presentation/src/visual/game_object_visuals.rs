use std::sync::Arc;

use xray_spawn::AlifeObjectItemArtefact;
use xrf_collections::HashMap;
use xrf_game_animation::CreatureKind;
use xrf_game_config::ConfigSource;
use xrf_game_contract::CreatureType;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry, Placements};
use xrf_game_server::GameConfigs;
use xrf_game_state::{GameArrivalObject, GameEntities, GamePose};
use xrf_level_source::LevelSpawnRelease;
use xrf_ltx::Ltx;
use xrf_renderer_contract::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_world::{WorldObjectMobility, WorldObjectModel};

use crate::visual::game_drawn_stand::GameDrawnStand;
use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_spawn_mark::GameSpawnMark;

/// Rules for drawing online objects, the same for spawned and created ones.
///
/// An object is drawn in the visual of its frame pose (`ObjectRegistry::get_visuals`), and one without a visual is not
/// drawn. A creature is movable, rests in its kind's idle and has no spawn group. Anything else is static, in the group
/// of its spawn mark or else in [`Self::GROUP`].
#[derive(Debug, Default)]
pub struct GameObjectVisuals {
  /// Spawn marks by id slot, only for objects in another group than [`Self::GROUP`].
  marks: Vec<Option<GameSpawnMark>>,
  /// Idle cycles of creatures.
  idle_poses: GameIdlePoses,
}

impl GameObjectVisuals {
  /// Group of every static object without a mark. The game shows and hides no category of its own, so all share one.
  const GROUP: RenderSpawnGroup = RenderSpawnGroup {
    category: RenderSpawnCategory::Props,
    is_released: false,
    is_detector_hidden: false,
  };

  /// Creates the rules with spawn `marks`; a later mark replaces an earlier one in its slot.
  pub(crate) fn new(marks: impl IntoIterator<Item = GameSpawnMark>) -> Self {
    let mut table: Self = Self::default();

    for mark in marks {
      let slot: usize = mark.id.get_index() as usize;

      if table.marks.len() <= slot {
        table.marks.resize_with(slot + 1, || None);
      }

      table.marks[slot] = Some(mark);
    }

    table
  }

  /// Creates the marks of the objects of `placements`, found in `objects` by their keys. `entities` names the
  /// config section of each.
  ///
  /// An object with a visual gets one when a new game releases it, or when `system.ltx` hides it until detected, as an
  /// artefact.
  pub(crate) fn of_placements(
    placements: &Placements,
    objects: &ObjectRegistry,
    entities: &GameEntities,
    configs: &GameConfigs,
  ) -> Self {
    // Its lists name objects as X-Ray's spawn does, and a placement's name is spelt as a definition's.
    let released: HashMap<String, LevelSpawnRelease> = LevelSpawnRelease::read_new_game(configs.get_project())
      .into_iter()
      .map(|(name, release)| (String::from(EntityName::new(&name).as_str()), release))
      .collect();
    let sections: &Ltx = configs.get_system().get_ltx();
    let marks: Vec<GameSpawnMark> = placements
      .iter()
      .filter_map(|placement| {
        let id: ObjectId = objects.find_by_placement(placement.key.as_str())?;

        objects.get_visuals().get(id)?;

        let group: RenderSpawnGroup = RenderSpawnGroup {
          is_released: LevelSpawnRelease::find(&released, &placement.name, objects.get_boxes().get(id).is_some())
            .is_some(),
          is_detector_hidden: sections
            .section(entities.get_section(&placement.entity))
            .is_some_and(AlifeObjectItemArtefact::is_detector_hidden),
          ..Self::GROUP
        };

        (group != Self::GROUP).then_some(GameSpawnMark { id, group })
      })
      .collect();

    Self {
      idle_poses: GameIdlePoses::default(),
      ..Self::new(marks)
    }
  }

  /// Returns the mark of the placed object `id`, or `None` for one without.
  pub(crate) fn get_mark(&self, id: ObjectId) -> Option<&GameSpawnMark> {
    self
      .marks
      .get(id.get_index() as usize)?
      .as_ref()
      .filter(|mark| mark.id == id)
  }

  /// Returns the presentation of `pose`, or `None` when it is not drawn: held, `player`, or without a visual.
  fn find_stand(&self, pose: &GamePose, player: ObjectId) -> Option<GameDrawnStand> {
    if pose.holder.is_some() || pose.id == player || pose.visual.is_none() {
      return None;
    }

    Some(self.get_free_stand(pose.id, pose.creature_type))
  }

  /// Returns the presentation of object `id` when online and not held, a creature of `creature_type` or any other.
  fn get_free_stand(&self, id: ObjectId, creature_type: Option<CreatureType>) -> GameDrawnStand {
    match creature_type {
      Some(r#type) => GameDrawnStand {
        idle: CreatureKind::of_type(r#type),
        group: None,
        mobility: WorldObjectMobility::Movable,
      },
      None => GameDrawnStand {
        idle: None,
        group: Some(self.get_mark(id).map_or(Self::GROUP, |mark| mark.group)),
        mobility: WorldObjectMobility::Static,
      },
    }
  }

  /// Returns the model of an object that comes online where a jump arrives, as the object provider will name it.
  pub(crate) fn name_arrival(&self, object: &GameArrivalObject) -> WorldObjectModel {
    let stand: GameDrawnStand = self.get_free_stand(object.id, object.creature_type);

    WorldObjectModel {
      visual: Arc::clone(&object.visual),
      pose: stand.idle.map(|kind| self.idle_poses.get(kind)),
      is_animated: object.is_animated,
    }
  }

  /// Returns the object visual `pose` is drawn with, or `None` when it is not drawn ([`Self::find_stand`]).
  pub(crate) fn get_drawn(&self, pose: &GamePose, player: ObjectId) -> Option<GameObjectVisual> {
    let stand: GameDrawnStand = self.find_stand(pose, player)?;

    Some(GameObjectVisual {
      id: pose.id,
      visual: Arc::clone(pose.visual.as_ref()?),
      pose: stand.idle.map(|kind| self.idle_poses.get(kind)),
      group: stand.group,
      mobility: stand.mobility,
    })
  }

  /// Returns the mobility `pose` is drawn with, without creating its object visual, or `None` when it is not drawn.
  pub fn get_mobility(&self, pose: &GamePose, player: ObjectId) -> Option<WorldObjectMobility> {
    self.find_stand(pose, player).map(|stand| stand.mobility)
  }

  /// Returns the number of spawn marks.
  pub(crate) fn count_marks(&self) -> usize {
    self.marks.iter().flatten().count()
  }
}
