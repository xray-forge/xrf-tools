use std::sync::Arc;

use xrf_game_animation::CreatureKind;
use xrf_game_contract::CreatureType;
use xrf_game_objects::ObjectId;
use xrf_game_state::{GameArrivalObject, GamePose};
use xrf_renderer_contract::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_world::{WorldObjectLight, WorldObjectMobility, WorldObjectModel};

use crate::visual::game_drawn_stand::GameDrawnStand;
use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;

/// Rules for drawing online objects, the same for spawned and created ones.
///
/// An object is drawn in the visual of its frame pose (`ObjectRegistry::get_visuals`), and one without a visual is not
/// drawn. A creature is movable, rests in its kind's idle and has no spawn group. Anything else is in [`Self::GROUP`]
/// and static, unless what is fitted to it changes its look or it is a projectile.
#[derive(Debug, Default)]
pub struct GameObjectVisuals {
  /// Idle cycles of creatures.
  idle_poses: GameIdlePoses,
}

impl GameObjectVisuals {
  /// Group of every static object. The game shows and hides no category of its own, so all share one.
  const GROUP: RenderSpawnGroup = RenderSpawnGroup {
    category: RenderSpawnCategory::Props,
    is_released: false,
    is_detector_hidden: false,
  };

  /// Returns the presentation of `pose`, or `None` when it is not drawn: held, `player`, or without a visual.
  fn find_stand(&self, pose: &GamePose, player: ObjectId) -> Option<GameDrawnStand> {
    if pose.holder.is_some() || pose.id == player || pose.visual.is_none() {
      return None;
    }

    Some(Self::get_free_stand(
      pose.creature_type,
      Self::is_posed(pose) || pose.is_projectile,
    ))
  }

  /// Returns whether the model of `pose` keeps its skeleton: to walk, or to show what is fitted to it.
  pub(crate) fn is_posed(pose: &GamePose) -> bool {
    pose.motion.is_some() || pose.appearance.is_some()
  }

  /// Returns the presentation of an object online and not held, a creature of `creature_type` or any other, which
  /// `is_moving` as a whole or by its pose. The world's cached shadows would not follow a static object.
  fn get_free_stand(creature_type: Option<CreatureType>, is_moving: bool) -> GameDrawnStand {
    match creature_type {
      Some(r#type) => GameDrawnStand {
        idle: CreatureKind::of_type(r#type),
        group: None,
        mobility: WorldObjectMobility::Movable,
      },
      None => GameDrawnStand {
        idle: None,
        group: Some(Self::GROUP),
        mobility: match is_moving {
          true => WorldObjectMobility::Movable,
          false => WorldObjectMobility::Static,
        },
      },
    }
  }

  /// Returns the model of an object that comes online where a jump arrives, as the object provider will name it.
  /// `None` for one without a visual.
  pub(crate) fn name_arrival(&self, object: &GameArrivalObject) -> Option<WorldObjectModel> {
    let stand: GameDrawnStand = Self::get_free_stand(object.creature_type, object.is_animated);

    Some(WorldObjectModel {
      visual: Arc::clone(object.visual.as_ref()?),
      pose: stand.idle.map(|kind| self.idle_poses.get(kind)),
      is_animated: object.is_animated,
    })
  }

  /// Returns the light that `pose` gives, drawn or not, unless it is held or is `player`.
  pub(crate) fn find_light(pose: &GamePose, player: ObjectId) -> Option<WorldObjectLight> {
    if pose.holder.is_some() || pose.id == player {
      return None;
    }

    Some(WorldObjectLight {
      light: Arc::clone(pose.light.as_ref()?),
      visual: pose.visual.clone(),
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
}
