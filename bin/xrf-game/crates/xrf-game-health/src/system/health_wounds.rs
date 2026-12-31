use std::time::Duration;

use xrf_game_attributes::{AttributeId, AttributeSources, CreatureAttributes};
use xrf_game_contract::Hit;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, RandomStreams, Store};
use xrf_random::{RandomAddress, RandomStream};

use crate::config::health_configs::HealthConfigs;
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
          opened.open(hit.bone.as_deref(), harm.damage_type, size);
        }

        size
      })
      .collect()
  }

  /// Closes the wounds of each living creature over `game_step` at its healing rate, including modifiers
  /// (`ChangeBleeding`). A creature whose wounds all closed loses its row.
  pub(crate) fn close_wounds(
    configs: &HealthConfigs,
    wounds: &mut Store<CreatureWounds, Online>,
    sources: AttributeSources<'_>,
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
        let rate: f32 = sources
          .read(objects, id, attributes.get(id))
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
}
