use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeId, AttributeSources, AttributeValues, CreatureAttributes};
use xrf_game_contract::Hit;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::config::health_configs::HealthConfigs;
use crate::hit::creature_harm::CreatureHarm;
use crate::system::health::Health;

impl Health<'_> {
  /// Changes the attributes of each living creature that its radiation and its hits change (`UpdateRadiation`,
  /// `ConditionHit`, `m_fRadiation`).
  ///
  /// An online creature first gains radiation over `game_step` from what it wears, and loses what it holds at its rate,
  /// both with modifiers. What `harms` add is then added, within the range of each attribute.
  pub(crate) fn change_attributes(
    configs: &HealthConfigs,
    sources: AttributeSources<'_>,
    attributes: &mut Store<CreatureAttributes, Online>,
    harms: &[(&Hit, CreatureHarm)],
    objects: &ObjectRegistry,
    game_step: Duration,
    tick: u64,
  ) {
    let seconds: f32 = game_step.as_secs_f32();
    let mut changes: BTreeMap<(ObjectId, AttributeId), f32> = BTreeMap::new();

    // A creature without a row may wear what irradiates it, so every one online is asked.
    for (id, _) in objects.get_online().iter() {
      if !objects.is_alive(id) {
        continue;
      }

      let Some(condition) = Self::find_condition(configs, id, objects) else {
        continue;
      };
      let values: AttributeValues<'_> = sources.read(objects, id, attributes.get(id));
      let mut rate: f32 = values.get_current(AttributeId::RADIATION_GAIN, 0.0);

      if values.get_value(AttributeId::RADIATION) > 0.0 {
        rate -= values.get_current(AttributeId::RADIATION_DECAY, condition.radiation_rate);
      }

      if rate != 0.0 {
        *changes.entry((id, AttributeId::RADIATION)).or_default() += rate * seconds;
      }
    }

    for (hit, harm) in harms {
      if let Some((attribute, amount)) = harm.filled
        && amount > 0.0
        && objects.is_alive(hit.target)
      {
        *changes.entry((hit.target, attribute)).or_default() += amount;
      }
    }

    for ((id, attribute), change) in changes {
      if !AttributeValues::new(sources.get_registry(), attributes.get(id)).is_base_changed_by(attribute, change) {
        continue;
      }

      if !attributes.contains(id) {
        attributes.insert(id, CreatureAttributes::default(), tick);
      }

      if let Some(mut row) = attributes.get_mut(id, tick) {
        row.change_base(attribute, change, sources.get_registry());
      }
    }
  }
}
