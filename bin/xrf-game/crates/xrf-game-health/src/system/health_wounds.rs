use std::collections::BTreeMap;
use std::time::Duration;

use xrf_game_attributes::{AttributeId, AttributeRegistry, AttributeValues, CreatureAttributes};
use xrf_game_contract::Hit;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRegistry};
use xrf_game_world::{Online, RandomStreams, Store};
use xrf_random::{RandomAddress, RandomStream};

use crate::config::creature_condition::CreatureCondition;
use crate::config::health_configs::HealthConfigs;
use crate::hit::creature_harm::CreatureHarm;
use crate::system::health::Health;
use crate::wound::creature_wounds::CreatureWounds;

impl Health<'_> {
  /// Kind of the draws that size each wound a hit opens.
  const WOUND_DOMAIN: u64 = RandomAddress::domain("health.wound");

  /// Opens the wound of each of `harms` on a living creature in `wounds` at `tick`, in order, as `AddWound` does: its
  /// size drawn between half and one and a half of the harm's, from the target's next stream of the tick. Returns each
  /// harm's size opened, none for a harm opening none or a creature already dead.
  pub(crate) fn open_wounds(
    (harms, wounds): (&[(&Hit, CreatureHarm)], &mut Store<CreatureWounds, Online>),
    (objects, random, tick): (&ObjectRegistry, &mut RandomStreams, u64),
  ) -> Vec<f32> {
    harms
      .iter()
      .map(|(hit, harm)| {
        // Wounds open only on the living (`GetHealth() > 0`), as health stood before the tick's losses.
        let is_alive: bool = objects
          .get_creatures()
          .get(hit.target)
          .is_some_and(|creature| creature.health > 0.0);

        if harm.wound <= 0.0 || !is_alive {
          return 0.0;
        }

        // `::Random.randF(0.5f, 1.5f)`.
        let mut stream: RandomStream = random.next(Self::WOUND_DOMAIN, hit.target, tick);
        let size: f32 = harm.wound * (0.5 + stream.next_f32());

        if !wounds.contains(hit.target) {
          wounds.insert(hit.target, CreatureWounds::default(), tick);
        }

        if let Some(mut opened) = wounds.get_mut(hit.target, tick) {
          opened.open(hit.bone.as_deref(), (hit.kind.get_taken(), size));
        }

        size
      })
      .collect()
  }

  /// Adds to `losses` what each living online creature loses and regains over `game_step`, each a game second, as
  /// `UpdateHealth`, `UpdateRadiation` and `CActorCondition::UpdateSatiety` change its health: its wounds' bleeding by
  /// its bleeding rate and the radiation it holds by its radiation health rate, less its health restore rate and what
  /// its hunger gives, the rates as its attribute modifiers change them.
  pub(crate) fn bleed(
    (configs, wounds): (&HealthConfigs, &Store<CreatureWounds, Online>),
    (registry, attributes): (&AttributeRegistry, &Store<CreatureAttributes, Online>),
    losses: &mut BTreeMap<ObjectId, f32>,
    (objects, game_step): (&ObjectRegistry, Duration),
  ) {
    let seconds: f32 = game_step.as_secs_f32();

    for (id, _) in objects.get_online().iter() {
      let Some(creature) = objects.get_creatures().get(id) else {
        continue;
      };
      let open: Option<&CreatureWounds> = wounds.get(id);
      let row: Option<&CreatureAttributes> = attributes.get(id);

      // `UpdateCondition` leaves the dead alone; one whole, unwounded and of no attributes has nothing to lose or
      // regain.
      if creature.health <= 0.0 || (open.is_none() && row.is_none() && creature.health >= Self::MAX_HEALTH) {
        continue;
      }

      let Some(condition) = Self::find_condition(configs, (id, objects)) else {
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

      // A regain alone at full health changes nothing, so the creature's row is left unwritten.
      let is_idle: bool = change < 0.0 && creature.health >= Self::MAX_HEALTH && !losses.contains_key(&id);

      if change != 0.0 && !is_idle {
        *losses.entry(id).or_default() += change;
      }
    }
  }

  /// Closes the `wounds` of each living creature over `game_step` by its wound healing rate a game second, as its
  /// attribute modifiers change it (`ChangeBleeding`), at `tick`, forgetting a creature whose wounds all closed.
  pub(crate) fn close_wounds(
    (configs, wounds): (&HealthConfigs, &mut Store<CreatureWounds, Online>),
    (registry, attributes): (&AttributeRegistry, &Store<CreatureAttributes, Online>),
    objects: &ObjectRegistry,
    (game_step, tick): (Duration, u64),
  ) {
    let seconds: f32 = game_step.as_secs_f32();
    let mut closed: Vec<ObjectId> = Vec::new();

    for (id, mut open) in wounds.iter_mut(tick) {
      let is_alive: bool = objects
        .get_creatures()
        .get(id)
        .is_some_and(|creature: &ObjectCreature| creature.health > 0.0);

      if let (true, Some(condition)) = (is_alive, Self::find_condition(configs, (id, objects))) {
        let rate: f32 = AttributeValues::new(registry, attributes.get(id))
          .get_current(AttributeId::WOUNDS_HEALING, condition.wound_healing_rate);

        open.close((rate * seconds, condition.min_wound_size));
      }

      if open.is_empty() {
        closed.push(id);
      }
    }

    for id in closed {
      wounds.remove(id);
    }
  }

  /// Returns the condition `configs` give creature `id`'s section; `None` for one without a creature section.
  pub(crate) fn find_condition<'c>(
    configs: &'c HealthConfigs,
    (id, objects): (ObjectId, &ObjectRegistry),
  ) -> Option<&'c CreatureCondition> {
    let section: &str = &objects.get_records().get(id)?.section;

    configs.get(section).map(|config| &config.condition)
  }
}
