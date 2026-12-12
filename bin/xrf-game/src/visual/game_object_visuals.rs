use std::borrow::Cow;
use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_game_animation::CreatureKind;
use xrf_game_config::ConfigSource;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_level_source::{LevelSpawnCategory, LevelSpawnRelease};
use xrf_ltx::Ltx;
use xrf_renderer_contract::RenderSpawnGroup;
use xrf_spawn::{AlifeClass, AlifeObject, SpawnPlacedObjects};
use xrf_world::WorldObjectMobility;

use crate::host::game_configs::GameConfigs;
use crate::state::game_pose::GamePose;
use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::spawn_id_index::SpawnIdIndex;

/// Presentation's object visuals of online objects. Spawn-placed objects keep the ones their packets give at a new
/// game, level viewer group, mobility and idle cycle, which never change afterwards; an object is drawn in the visual
/// its frame pose wears (`ObjectRegistry::get_visuals`), over its packet's object visual or, made in play, alone: a
/// creature walking, an item where it lies. Nothing here reaches game state; an object with neither is drawn as nothing.
#[derive(Debug, Default)]
pub struct GameObjectVisuals {
  /// Spawn-placed objects' object visuals by id slot, each keeping its id.
  object_visuals: Vec<Option<GameObjectVisual>>,
  /// Idle cycles creatures rest in.
  idle_poses: GameIdlePoses,
}

impl GameObjectVisuals {
  /// Creates a table of spawn-placed `object_visuals`, a later one replacing any in its slot.
  pub fn new(object_visuals: impl IntoIterator<Item = GameObjectVisual>) -> Self {
    let mut table: Self = Self::default();

    for object_visual in object_visuals {
      let slot: usize = object_visual.id.get_index() as usize;

      if table.object_visuals.len() <= slot {
        table.object_visuals.resize_with(slot + 1, || None);
      }

      table.object_visuals[slot] = Some(object_visual);
    }

    table
  }

  /// Creates object visuals for spawn-placed registry objects, found by their records' spawn ids, by level viewer
  /// rules: visual, category, release marks from new-game releases, and hidden-until-detected artefacts per
  /// `system.ltx`. Creatures idle in their kind's cycle and stand movable.
  pub(crate) fn of_spawn(placed: &SpawnPlacedObjects, objects: &ObjectRegistry, configs: &GameConfigs) -> Self {
    let released: HashMap<String, LevelSpawnRelease> = configs.read_new_game_releases();
    let sections: &Ltx = configs.get_system().get_ltx();
    let idle_poses: GameIdlePoses = GameIdlePoses::default();
    let packets: SpawnIdIndex<&AlifeObject> =
      SpawnIdIndex::new(placed.objects.iter().map(|placed| &placed.object), |object| {
        object.header.spawn_id
      });

    if packets.count_unkeyed() > 0 {
      log::warn!(
        "{} spawn objects carry spawn id {}, which marks an object created during play, and are drawn as nothing",
        packets.count_unkeyed(),
        ObjectRecord::NO_SPAWN_ID
      );
    }

    let mut visuals: HashMap<&str, Arc<str>> = HashMap::new();
    let object_visuals: Vec<GameObjectVisual> = objects
      .get_records()
      .iter()
      .filter_map(|(id, record)| {
        let object: &AlifeObject = packets.find(record.spawn_id)?;
        let (category, visual) = LevelSpawnCategory::get_drawn_visual(object)?;

        Some(GameObjectVisual {
          id,
          visual: Arc::clone(visuals.entry(visual).or_insert_with(|| Arc::from(visual))),
          pose: CreatureKind::of_class(&record.class).map(|kind| idle_poses.get(kind)),
          group: Some(category.get_group(object, LevelSpawnRelease::find(&released, object), Some(sections))),
          mobility: Self::get_mobility(objects, id),
        })
      })
      .collect();

    Self {
      idle_poses,
      ..Self::new(object_visuals)
    }
  }

  /// Returns the mobility `id` stands with: `Movable` for a creature, which may walk, `Static` for anything else.
  fn get_mobility(objects: &ObjectRegistry, id: ObjectId) -> WorldObjectMobility {
    if objects.get_creatures().contains(id) {
      WorldObjectMobility::Movable
    } else {
      WorldObjectMobility::Static
    }
  }

  /// Returns spawn-placed `id`'s object visual; `None` for one created in play or drawn as nothing.
  pub fn get(&self, id: ObjectId) -> Option<&GameObjectVisual> {
    self
      .object_visuals
      .get(id.get_index() as usize)?
      .as_ref()
      .filter(|object_visual| object_visual.id == id)
  }

  /// Returns the object visual `pose` is drawn with; `None` when held, for `player`, seen in first person, or drawn as
  /// nothing. An object wears its pose's visual over its packet's object visual, and one with none, made in play, is
  /// drawn as [`Self::get_made`] says.
  pub(crate) fn get_drawn(&self, pose: &GamePose, player: ObjectId) -> Option<Cow<'_, GameObjectVisual>> {
    if pose.holder.is_some() || pose.id == player {
      return None;
    }

    match (self.get(pose.id), &pose.visual) {
      (Some(placed), Some(worn)) if placed.visual != *worn => Some(Cow::Owned(GameObjectVisual {
        visual: Arc::clone(worn),
        ..placed.clone()
      })),
      (Some(placed), _) => Some(Cow::Borrowed(placed)),
      (None, Some(worn)) => self.get_made(pose, worn).map(Cow::Owned),
      (None, None) => None,
    }
  }

  /// Returns the object visual of `pose`, made in play and wearing `worn`: a creature stands movable in its kind's
  /// idle, in no group; anything else stands static in its class's level viewer group, neither released nor hidden
  /// until detected, those being marks of the spawn. `None` for a class the viewer does not draw.
  fn get_made(&self, pose: &GamePose, worn: &Arc<str>) -> Option<GameObjectVisual> {
    let made =
      |group: Option<RenderSpawnGroup>, mobility: WorldObjectMobility, idle: Option<Arc<str>>| GameObjectVisual {
        id: pose.id,
        visual: Arc::clone(worn),
        pose: idle,
        group,
        mobility,
      };

    if let Some(kind) = CreatureKind::of_class(&pose.class) {
      return Some(made(
        None,
        WorldObjectMobility::Movable,
        Some(self.idle_poses.get(kind)),
      ));
    }

    let category: LevelSpawnCategory = LevelSpawnCategory::of_class(&AlifeClass::from_cls_id(&pose.class))?;
    let group: RenderSpawnGroup = RenderSpawnGroup {
      category: category.into(),
      is_released: false,
      is_detector_hidden: false,
    };

    Some(made(Some(group), WorldObjectMobility::Static, None))
  }

  /// Returns the number of spawn-placed objects' object visuals.
  pub fn count(&self) -> usize {
    self.object_visuals.iter().flatten().count()
  }
}
