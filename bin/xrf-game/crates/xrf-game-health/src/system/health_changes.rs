use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeId, CreatureAttributeChange};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::config::health_configs::HealthConfigs;
use crate::system::health::Health;
use crate::wound::creature_wounds::CreatureWounds;

impl Health<'_> {
  /// Applies the health and wound changes of `changes` to living creatures. Changes to other attributes are left to
  /// their owners.
  ///
  /// A change of health joins `losses` and applies with the tick's other changes (`ChangeHealth`). A change of wounds
  /// closes them at once by its size (`ChangeBleeding`, `CWound::Incarnation`).
  pub(crate) fn take_changes(
    configs: &HealthConfigs,
    wounds: &mut Store<CreatureWounds, Online>,
    changes: &[CreatureAttributeChange],
    losses: &mut BTreeMap<ObjectId, f32>,
    objects: &ObjectRegistry,
    tick: u64,
  ) {
    for change in changes {
      let id: ObjectId = change.creature;

      if !objects.is_alive(id) {
        continue;
      }

      match change.attribute {
        AttributeId::HEALTH => *losses.entry(id).or_default() -= change.amount,
        AttributeId::WOUNDS => Self::close_by(configs, wounds, id, change.amount, objects, tick),
        _ => {}
      }
    }
  }

  /// Closes every wound of creature `id` by `size` at `tick`, and removes its row once all are closed.
  fn close_by(
    configs: &HealthConfigs,
    wounds: &mut Store<CreatureWounds, Online>,
    id: ObjectId,
    size: f32,
    objects: &ObjectRegistry,
    tick: u64,
  ) {
    let Some(condition) = Self::find_condition(configs, id, objects) else {
      return;
    };
    let is_closed: bool = match wounds.get_mut(id, tick) {
      Some(mut open) if size > 0.0 => {
        open.close(size, condition.min_wound_size);

        open.is_empty()
      }
      _ => false,
    };

    if is_closed {
      wounds.remove(id);
    }
  }
}
