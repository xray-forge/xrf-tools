use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeId, AttributeSources, AttributeValues, CreatureAttributes};
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::config::health_configs::HealthConfigs;
use crate::definition::creature_condition::CreatureCondition;
use crate::system::condition_change::ConditionChange;
use crate::system::health::Health;
use crate::wound::creature_wounds::CreatureWounds;

impl Health<'_> {
  /// Returns how the condition of each living online creature changes over `game_step`, in id order (`UpdateHealth`,
  /// `UpdateRadiation`, `CActorCondition::UpdateSatiety`).
  ///
  /// Bleeding and the radiation it holds take health, and the restore rate and satiety give it. It gains radiation from
  /// what it wears, and what it holds decays. All rates are per game second and include the creature's modifiers, which
  /// are summed once for both.
  pub(crate) fn list_condition_changes(
    configs: &HealthConfigs,
    wounds: &Store<CreatureWounds, Online>,
    sources: AttributeSources<'_>,
    attributes: &Store<CreatureAttributes, Online>,
    objects: &ObjectRegistry,
    game_step: Duration,
  ) -> Vec<ConditionChange> {
    let seconds: f32 = game_step.as_secs_f32();
    let mut changes: Vec<ConditionChange> = Vec::new();

    // A creature without a row may wear what heals or irradiates it, so every one online is asked.
    for (id, _) in objects.get_online().iter() {
      // X-Ray's `UpdateCondition` skips the dead. Most objects online are items, which are not alive either.
      if !objects.is_alive(id) {
        continue;
      }

      let Some(condition) = Self::find_condition(configs, id, objects) else {
        continue;
      };
      let values: AttributeValues<'_> = sources.read(objects, id, attributes.get(id));
      let bleeding: f32 = wounds
        .get(id)
        .map_or(0.0, |open| open.get_bleeding(condition.bleeding_factor));
      let restored: f32 = values.get_current(AttributeId::HEALTH_RESTORE, condition.health_restore_rate)
        + condition
          .hunger
          .map_or(0.0, |hunger| hunger.get_health(values.get_value(AttributeId::SATIETY)));
      let held: f32 = values.get_value(AttributeId::RADIATION);
      let irradiated: f32 = held * condition.radiation_health_rate;
      let mut radiation: f32 = values.get_current(AttributeId::RADIATION_GAIN, 0.0);

      if held > 0.0 {
        radiation -= values.get_current(AttributeId::RADIATION_DECAY, condition.radiation_rate);
      }

      changes.push(ConditionChange {
        creature: id,
        loss: (bleeding * condition.bleeding_rate + irradiated - restored) * seconds,
        radiation: radiation * seconds,
      });
    }

    changes
  }

  /// Adds the health that each of `changes` takes or gives to `losses`.
  pub(crate) fn add_losses(
    changes: &[ConditionChange],
    losses: &mut BTreeMap<ObjectId, f32>,
    objects: &ObjectRegistry,
  ) {
    for ConditionChange { creature, loss, .. } in changes {
      // A gain at full health changes nothing, so the creature's row is not written.
      let is_idle: bool = *loss < 0.0
        && !losses.contains_key(creature)
        && objects
          .get_creatures()
          .get(*creature)
          .is_some_and(|row| row.health >= Self::MAX_HEALTH);

      if *loss != 0.0 && !is_idle {
        *losses.entry(*creature).or_default() += loss;
      }
    }
  }

  /// Returns the condition of creature `id` from `configs`, or `None` for an object that is no defined creature.
  pub(crate) fn find_condition<'c>(
    configs: &'c HealthConfigs,
    id: ObjectId,
    objects: &ObjectRegistry,
  ) -> Option<&'c CreatureCondition> {
    let entity: &EntityName = &objects.get_records().get(id)?.entity;

    configs.get(entity).map(|creature| &creature.health.condition)
  }
}
