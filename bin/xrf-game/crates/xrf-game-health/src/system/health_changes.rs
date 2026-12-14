use std::collections::BTreeMap;

use xrf_game_attributes::{AttributeId, CreatureAttributeChange};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::config::health_configs::HealthConfigs;
use crate::system::health::Health;
use crate::wound::creature_wounds::CreatureWounds;

impl Health<'_> {
  /// Takes each of `changes` to health and wounds, the attributes health keeps, on its living creature at `tick`: health
  /// joins `losses` as a regain or a loss, applied with the tick's other changes (`ChangeHealth`), and wounds close at
  /// once by its size (`ChangeBleeding`, `CWound::Incarnation`), a creature whose wounds all closed forgotten. The dead
  /// take none, as `UpdateCondition` leaves them alone; changes to other attributes are their keepers'.
  pub(crate) fn take_changes(
    (configs, wounds): (&HealthConfigs, &mut Store<CreatureWounds, Online>),
    changes: &[CreatureAttributeChange],
    losses: &mut BTreeMap<ObjectId, f32>,
    (objects, tick): (&ObjectRegistry, u64),
  ) {
    for change in changes {
      let id: ObjectId = change.creature;

      if !Self::is_alive(objects, id) {
        continue;
      }

      match change.attribute {
        AttributeId::HEALTH => *losses.entry(id).or_default() -= change.amount,
        AttributeId::WOUNDS => Self::close_by((configs, wounds), (id, change.amount), (objects, tick)),
        _ => {}
      }
    }
  }

  /// Closes each kind of each of creature `id`'s wounds by `size` at `tick`, forgetting it once all closed.
  fn close_by(
    (configs, wounds): (&HealthConfigs, &mut Store<CreatureWounds, Online>),
    (id, size): (ObjectId, f32),
    (objects, tick): (&ObjectRegistry, u64),
  ) {
    let Some(condition) = Self::find_condition(configs, (id, objects)) else {
      return;
    };
    let is_closed: bool = match wounds.get_mut(id, tick) {
      Some(mut open) if size > 0.0 => {
        open.close((size, condition.min_wound_size));

        open.is_empty()
      }
      _ => false,
    };

    if is_closed {
      wounds.remove(id);
    }
  }
}
