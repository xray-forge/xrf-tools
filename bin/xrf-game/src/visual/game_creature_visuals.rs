use std::collections::HashMap;
use std::sync::Arc;

use xrf_game_objects::{ObjectRecord, ObjectRegistry};
use xrf_spawn::AlifeClass;

use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// Visuals of creatures the game created or dressed, from the visual each record wears (`ObjectRegistry::get_visuals`),
/// the one its body is read from, so a creature is drawn in the visual it is hit in: a monster's section `visual`, a
/// stalker's specific character's (`set_specific_character`). A created creature rests in its class's idle cycle
/// (`GameIdlePoses`); a spawned one keeps its packet's look, wearing its record's visual where a character dressed it
/// in another. Each is drawn where its record stands.
pub(crate) struct GameCreatureVisuals;

impl GameCreatureVisuals {
  /// Lists object visuals for the creatures in `objects` wearing a visual, one `Arc` per visual: every created one,
  /// resting in its class cycle from `poses` and standing movable, and every spawned one whose visual differs from its
  /// look in `spawned`.
  pub(crate) fn list(
    objects: &ObjectRegistry,
    spawned: &GameObjectVisuals,
    poses: &GameIdlePoses,
  ) -> Vec<GameObjectVisual> {
    let mut visuals: HashMap<&str, Arc<str>> = HashMap::new();
    let mut object_visuals: Vec<GameObjectVisual> = Vec::new();

    for (id, worn) in objects.get_visuals().iter() {
      let Some(record) = objects.get_records().get(id) else {
        continue;
      };
      let visual: Arc<str> = Arc::clone(
        visuals
          .entry(worn.name.as_str())
          .or_insert_with(|| Arc::from(worn.name.as_str())),
      );

      if record.spawn_id != ObjectRecord::NO_SPAWN_ID {
        if let Some(object_visual) = spawned.get(id).filter(|object_visual| object_visual.visual != visual) {
          object_visuals.push(GameObjectVisual {
            visual,
            ..object_visual.clone()
          });
        }

        continue;
      }

      object_visuals.push(GameObjectVisual {
        id,
        visual,
        pose: poses.get(&AlifeClass::from_cls_id(&record.class)),
        group: None,
        mobility: GameObjectVisuals::get_mobility(objects, id),
        is_walked: false,
      });
    }

    object_visuals
  }
}
