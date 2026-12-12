use std::collections::BTreeMap;

use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::Store;

use crate::config::health_configs::HealthConfigs;
use crate::medicine::creature_medicine::CreatureMedicine;
use crate::system::health::Health;
use crate::wound::creature_wounds::CreatureWounds;

impl Health<'_> {
  /// Makes each of `medicines` on its living creature at `tick`: its health joins `losses` as a regain, applied with
  /// the tick's other changes, and its wounds close at once by the medicine's size (`CWound::Incarnation`), a creature
  /// whose wounds all closed forgotten. The dead take none, as `UpdateCondition` leaves them alone.
  pub(crate) fn cure(
    (configs, wounds): (&HealthConfigs, &mut Store<CreatureWounds>),
    medicines: &[CreatureMedicine],
    losses: &mut BTreeMap<ObjectId, f32>,
    (objects, tick): (&ObjectRegistry, u64),
  ) {
    for medicine in medicines {
      let id: ObjectId = medicine.creature;

      if !Self::is_alive(objects, id) {
        continue;
      }

      if medicine.health != 0.0 {
        *losses.entry(id).or_default() -= medicine.health;
      }

      let Some(condition) = Self::find_condition(configs, (id, objects)) else {
        continue;
      };
      let is_closed: bool = match wounds.get_mut(id, tick) {
        Some(mut open) if medicine.wounds > 0.0 => {
          open.close((medicine.wounds, condition.min_wound_size));

          open.is_empty()
        }
        _ => false,
      };

      if is_closed {
        wounds.remove(id);
      }
    }
  }
}
