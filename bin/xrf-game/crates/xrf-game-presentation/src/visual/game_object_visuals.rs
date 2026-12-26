use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_game_animation::CreatureKind;
use xrf_game_config::ConfigSource;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_server::GameConfigs;
use xrf_game_state::{GameArrivalObject, GamePose, SpawnIdIndex};
use xrf_level_presentation::LevelSpawnCategory;
use xrf_level_source::LevelSpawnRelease;
use xrf_ltx::Ltx;
use xrf_renderer_contract::RenderSpawnGroup;
use xrf_spawn::{AlifeClass, AlifeObject, ClsId, SpawnPlacedObjects};
use xrf_world::{WorldObjectMobility, WorldObjectModel};

use crate::visual::game_drawn_stand::GameDrawnStand;
use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_spawn_mark::GameSpawnMark;

/// Rules for drawing online objects, the same for spawned and created ones.
///
/// An object is drawn in the visual of its frame pose (`ObjectRegistry::get_visuals`). A creature is movable, rests in
/// its kind's idle and has no viewer group. Anything else is static, in the viewer group of its class
/// (`LevelSpawnCategory::of_class`) or of its spawn mark. An object without a visual, or of a class the viewer does not
/// draw, is not drawn.
#[derive(Debug, Default)]
pub struct GameObjectVisuals {
  /// Spawn marks by id slot, only for objects whose class alone does not decide their group.
  marks: Vec<Option<GameSpawnMark>>,
  /// Idle cycles of creatures.
  idle_poses: GameIdlePoses,
}

impl GameObjectVisuals {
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

  /// Creates the marks of the spawned objects, found in the registry by the spawn ids of their records.
  ///
  /// An object gets one when the level viewer puts it in another group than its class's: released by a new game, an
  /// artefact `system.ltx` hides until detected, or a lamp spawned on R2.
  pub(crate) fn of_spawn(placed: &SpawnPlacedObjects, objects: &ObjectRegistry, configs: &GameConfigs) -> Self {
    let released: HashMap<String, LevelSpawnRelease> = LevelSpawnRelease::read_new_game(configs.get_project());
    let sections: &Ltx = configs.get_system().get_ltx();
    let packets: SpawnIdIndex<&AlifeObject> =
      SpawnIdIndex::new(placed.objects.iter().map(|placed| &placed.object), |object| {
        object.header.spawn_id
      });

    if packets.count_unkeyed() > 0 {
      log::warn!(
        "{} spawn objects carry spawn id {}, which marks an object created during play, and stand by their class alone",
        packets.count_unkeyed(),
        ObjectRecord::NO_SPAWN_ID
      );
    }

    let marks: Vec<GameSpawnMark> = objects
      .get_records()
      .iter()
      .filter_map(|(id, record)| {
        let object: &AlifeObject = packets.find(record.spawn_id)?;
        let (category, _) = LevelSpawnCategory::get_drawn_visual(object)?;
        let group: RenderSpawnGroup =
          category.get_group(object, LevelSpawnRelease::find(&released, object), Some(sections));

        GameSpawnMark::of_group(id, group, &AlifeClass::from_cls_id(&record.class))
      })
      .collect();

    Self {
      idle_poses: GameIdlePoses::default(),
      ..Self::new(marks)
    }
  }

  /// Returns the mark of the spawned object `id`, or `None` when its class decides alone.
  pub(crate) fn get_mark(&self, id: ObjectId) -> Option<&GameSpawnMark> {
    self
      .marks
      .get(id.get_index() as usize)?
      .as_ref()
      .filter(|mark| mark.id == id)
  }

  /// Returns the presentation of `pose`, or `None` when it is not drawn: held, `player`, without a visual, or of an
  /// undrawn class.
  fn find_stand(&self, pose: &GamePose, player: ObjectId) -> Option<GameDrawnStand> {
    if pose.holder.is_some() || pose.id == player || pose.visual.is_none() {
      return None;
    }

    self.find_class_stand(pose.id, &pose.class)
  }

  /// Returns the presentation of object `id` of class `cls_id` when online and not held, or `None` for an undrawn
  /// class.
  fn find_class_stand(&self, id: ObjectId, cls_id: &ClsId) -> Option<GameDrawnStand> {
    let class: AlifeClass = AlifeClass::from_cls_id(cls_id);

    if class.is_creature() {
      return Some(GameDrawnStand {
        idle: CreatureKind::of_class(cls_id),
        group: None,
        mobility: WorldObjectMobility::Movable,
      });
    }

    let group: RenderSpawnGroup = match self.get_mark(id) {
      Some(mark) => mark.group,
      None => GameSpawnMark::get_plain_group(&class)?,
    };

    Some(GameDrawnStand {
      idle: None,
      group: Some(group),
      mobility: WorldObjectMobility::Static,
    })
  }

  /// Returns the model of an object that comes online where a jump arrives, as the object provider will name it, or
  /// `None` for an undrawn one.
  pub(crate) fn name_arrival(&self, object: &GameArrivalObject) -> Option<WorldObjectModel> {
    let stand: GameDrawnStand = self.find_class_stand(object.id, &object.class)?;

    Some(WorldObjectModel {
      visual: Arc::clone(&object.visual),
      pose: stand.idle.map(|kind| self.idle_poses.get(kind)),
      is_animated: object.is_animated,
    })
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
