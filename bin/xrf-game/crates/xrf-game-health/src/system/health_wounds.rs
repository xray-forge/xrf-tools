use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeId, AttributeRegistry, AttributeValues, CreatureAttributes};
use xrf_game_contract::Hit;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_world::{Online, RandomStreams, Store};
use xrf_random::{RandomAddress, RandomStream};

use crate::config::health_configs::HealthConfigs;
use crate::definition::creature_condition::CreatureCondition;
use crate::hit::creature_harm::CreatureHarm;
use crate::system::health::Health;
use crate::wound::creature_wounds::CreatureWounds;

impl Health<'_> {
  /// Random domain of the draws that size the wounds.
  const WOUND_DOMAIN: u64 = RandomAddress::domain("health.wound");

  /// Opens the wounds of `harms` on living creatures, in order, and returns the size of each (`AddWound`).
  ///
  /// The size is drawn between 0.5 and 1.5 of the harm's from the target's next stream of the tick. It is 0 for a harm
  /// without a wound and for a creature already dead.
  pub(crate) fn open_wounds(
    harms: &[(&Hit, CreatureHarm)],
    wounds: &mut Store<CreatureWounds, Online>,
    objects: &ObjectRegistry,
    random: &mut RandomStreams,
    tick: u64,
  ) -> Vec<f32> {
    harms
      .iter()
      .map(|(hit, harm)| {
        // X-Ray opens wounds only on the living (`GetHealth() > 0`), by the health before the tick's losses.
        if harm.wound <= 0.0 || !objects.is_alive(hit.target) {
          return 0.0;
        }

        // X-Ray draws `::Random.randF(0.5f, 1.5f)`.
        let mut stream: RandomStream = random.next(Self::WOUND_DOMAIN, hit.target, tick);
        let size: f32 = harm.wound * (0.5 + stream.next_f32());

        if !wounds.contains(hit.target) {
          wounds.insert(hit.target, CreatureWounds::default(), tick);
        }

        if let Some(mut opened) = wounds.get_mut(hit.target, tick) {
          opened.open(hit.bone.as_deref(), hit.kind.get_taken(), size);
        }

        size
      })
      .collect()
  }

  /// Adds to `losses` the health that each living online creature loses and regains over `game_step` (`UpdateHealth`,
  /// `UpdateRadiation`, `CActorCondition::UpdateSatiety`).
  ///
  /// Bleeding and radiation take health, and the restore rate and satiety give it. All rates are per game second and
  /// include the creature's modifiers.
  pub(crate) fn bleed(
    configs: &HealthConfigs,
    wounds: &Store<CreatureWounds, Online>,
    registry: &AttributeRegistry,
    attributes: &Store<CreatureAttributes, Online>,
    losses: &mut BTreeMap<ObjectId, f32>,
    objects: &ObjectRegistry,
    game_step: Duration,
  ) {
    let seconds: f32 = game_step.as_secs_f32();

    for (id, _) in objects.get_online().iter() {
      let Some(creature) = objects.get_creatures().get(id) else {
        continue;
      };
      let open: Option<&CreatureWounds> = wounds.get(id);
      let row: Option<&CreatureAttributes> = attributes.get(id);

      // X-Ray's `UpdateCondition` skips the dead. A creature at full health without wounds or attributes has nothing to
      // change.
      if !creature.is_alive() || (open.is_none() && row.is_none() && creature.health >= Self::MAX_HEALTH) {
        continue;
      }

      let Some(condition) = Self::find_condition(configs, id, objects) else {
        continue;
      };
      let bleeding: f32 = open.map_or(0.0, |open| open.get_bleeding(condition.bleeding_factor));
      let values: AttributeValues<'_> = AttributeValues::new(registry, row);
      let restored: f32 = values.get_current(AttributeId::HEALTH_RESTORE, condition.health_restore_rate)
        + condition
          .hunger
          .map_or(0.0, |hunger| hunger.get_health(values.get_value(AttributeId::SATIETY)));
      let irradiated: f32 = values.get_value(AttributeId::RADIATION) * condition.radiation_health_rate;
      let change: f32 = (bleeding * condition.bleeding_rate + irradiated - restored) * seconds;

      // A gain at full health changes nothing, so the creature's row is not written.
      let is_idle: bool = change < 0.0 && creature.health >= Self::MAX_HEALTH && !losses.contains_key(&id);

      if change != 0.0 && !is_idle {
        *losses.entry(id).or_default() += change;
      }
    }
  }

  /// Closes the wounds of each living creature over `game_step` at its healing rate, including modifiers
  /// (`ChangeBleeding`). A creature whose wounds all closed loses its row.
  pub(crate) fn close_wounds(
    configs: &HealthConfigs,
    wounds: &mut Store<CreatureWounds, Online>,
    registry: &AttributeRegistry,
    attributes: &Store<CreatureAttributes, Online>,
    objects: &ObjectRegistry,
    game_step: Duration,
    tick: u64,
  ) {
    let seconds: f32 = game_step.as_secs_f32();
    let mut closed: Vec<ObjectId> = Vec::new();

    for (id, mut open) in wounds.iter_mut(tick) {
      if objects.is_alive(id)
        && let Some(condition) = Self::find_condition(configs, id, objects)
      {
        let rate: f32 = AttributeValues::new(registry, attributes.get(id))
          .get_current(AttributeId::WOUNDS_HEALING, condition.wound_healing_rate);

        open.close(rate * seconds, condition.min_wound_size);
      }

      if open.is_empty() {
        closed.push(id);
      }
    }

    for id in closed {
      wounds.remove(id);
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
