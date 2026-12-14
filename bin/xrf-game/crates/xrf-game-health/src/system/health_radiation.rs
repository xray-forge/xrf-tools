use std::collections::BTreeMap;
use std::time::Duration;

use xrf_game_attributes::{AttributeId, AttributeRegistry, AttributeValues, CreatureAttributes};
use xrf_game_contract::Hit;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::config::health_configs::HealthConfigs;
use crate::hit::creature_harm::CreatureHarm;
use crate::system::health::Health;

impl Health<'_> {
  /// Changes the radiation each living creature holds at `tick` as `UpdateRadiation` and `ConditionHit` change
  /// `m_fRadiation`: an online one's leaves over `game_step` by its radiation rate as its modifiers change it, then what
  /// each of `harms` brought is added, held within its attribute's range.
  pub(crate) fn irradiate(
    (configs, registry, attributes): (
      &HealthConfigs,
      &AttributeRegistry,
      &mut Store<CreatureAttributes, Online>,
    ),
    harms: &[(&Hit, CreatureHarm)],
    (objects, game_step, tick): (&ObjectRegistry, Duration, u64),
  ) {
    let seconds: f32 = game_step.as_secs_f32();
    let mut changes: BTreeMap<ObjectId, f32> = BTreeMap::new();

    for (id, row) in attributes.iter() {
      let values: AttributeValues<'_> = AttributeValues::new(registry, Some(row));

      if values.get_value(AttributeId::RADIATION) <= 0.0
        || !objects.get_online().contains(id)
        || !Self::is_alive(objects, id)
      {
        continue;
      }

      if let Some(condition) = Self::find_condition(configs, (id, objects)) {
        let rate: f32 = values.get_current(AttributeId::RADIATION_DECAY, condition.radiation_rate);

        *changes.entry(id).or_default() -= rate * seconds;
      }
    }

    for (hit, harm) in harms {
      if harm.radiation > 0.0 && Self::is_alive(objects, hit.target) {
        *changes.entry(hit.target).or_default() += harm.radiation;
      }
    }

    for (id, change) in changes {
      if change == 0.0 {
        continue;
      }

      if !attributes.contains(id) {
        attributes.insert(id, CreatureAttributes::default(), tick);
      }

      if let Some(mut row) = attributes.get_mut(id, tick) {
        row.change_base(AttributeId::RADIATION, change, registry);
      }
    }
  }

  /// Returns whether creature `id` has health left; `false` for an object with no creature row.
  pub(crate) fn is_alive(objects: &ObjectRegistry, id: ObjectId) -> bool {
    objects
      .get_creatures()
      .get(id)
      .is_some_and(|creature| creature.health > 0.0)
  }
}
