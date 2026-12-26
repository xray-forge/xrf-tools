use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeId, AttributeRegistry, AttributeValues, CreatureAttributes};
use xrf_game_contract::Hit;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::config::health_configs::HealthConfigs;
use crate::hit::creature_harm::CreatureHarm;
use crate::system::health::Health;

impl Health<'_> {
  /// Changes the radiation of each living creature (`UpdateRadiation`, `ConditionHit`, `m_fRadiation`).
  ///
  /// An online creature first loses radiation over `game_step` at its rate, including modifiers. The radiation of
  /// `harms` is then added, within the range of the attribute.
  pub(crate) fn irradiate(
    configs: &HealthConfigs,
    registry: &AttributeRegistry,
    attributes: &mut Store<CreatureAttributes, Online>,
    harms: &[(&Hit, CreatureHarm)],
    objects: &ObjectRegistry,
    game_step: Duration,
    tick: u64,
  ) {
    let seconds: f32 = game_step.as_secs_f32();
    let mut changes: BTreeMap<ObjectId, f32> = BTreeMap::new();

    for (id, row) in attributes.iter() {
      let values: AttributeValues<'_> = AttributeValues::new(registry, Some(row));

      if values.get_value(AttributeId::RADIATION) <= 0.0 || !objects.get_online().contains(id) || !objects.is_alive(id)
      {
        continue;
      }

      if let Some(condition) = Self::find_condition(configs, id, objects) {
        let rate: f32 = values.get_current(AttributeId::RADIATION_DECAY, condition.radiation_rate);

        *changes.entry(id).or_default() -= rate * seconds;
      }
    }

    for (hit, harm) in harms {
      if harm.radiation > 0.0 && objects.is_alive(hit.target) {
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
}
