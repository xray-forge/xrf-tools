use std::collections::BTreeMap;
use std::time::Duration;

use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRegistry};
use xrf_random::{RandomAddress, RandomStream};

use crate::config::creature_condition::CreatureCondition;
use crate::config::health_configs::HealthConfigs;
use crate::hit::creature_harm::CreatureHarm;
use crate::hit::creature_hit::CreatureHit;
use crate::system::health::Health;
use crate::wound::creature_wounds::CreatureWounds;

impl Health {
  /// Kind of the draws that size each wound a hit opens.
  const WOUND_DOMAIN: u64 = RandomAddress::domain("health.wound");

  /// Opens the wound of each of `harms` on a living creature at `tick`, in order, as `AddWound` does: its size drawn
  /// between half and one and a half of the harm's, keyed by `seed`. Returns each harm's size opened, none for a harm
  /// opening none or a creature already dead.
  pub(crate) fn open_wounds(
    &mut self,
    harms: &[(&CreatureHit, CreatureHarm)],
    (objects, seed, tick): (&ObjectRegistry, u64, u64),
  ) -> Vec<f32> {
    let mut random: RandomStream = RandomStream::new(
      seed,
      RandomAddress {
        domain: Self::WOUND_DOMAIN,
        step: tick,
        ..RandomAddress::default()
      },
    );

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
        let size: f32 = harm.wound * (0.5 + random.next_f32());

        self
          .wounds
          .entry(hit.target)
          .or_default()
          .open(hit.bone.as_deref(), (hit.kind.get_taken(), size));

        size
      })
      .collect()
  }

  /// Adds to `losses` what each living online creature bleeds by its wounds and regains over `game_step`, as
  /// `UpdateHealth` does: its bleeding by its bleeding rate, less its health restore rate, each a game second.
  pub(crate) fn bleed(&self, losses: &mut BTreeMap<ObjectId, f32>, (objects, game_step): (&ObjectRegistry, Duration)) {
    let seconds: f32 = game_step.as_secs_f32();

    for (id, _) in objects.get_online().iter() {
      let Some(creature) = objects.get_creatures().get(id) else {
        continue;
      };
      let wounds: Option<&CreatureWounds> = self.wounds.get(&id);

      // `UpdateCondition` leaves the dead alone; one whole and unwounded has nothing to bleed or regain.
      if creature.health <= 0.0 || (wounds.is_none() && creature.health >= Self::MAX_HEALTH) {
        continue;
      }

      let Some(condition) = Self::find_condition(&self.configs, (id, objects)) else {
        continue;
      };
      let bleeding: f32 = wounds.map_or(0.0, |wounds| wounds.get_bleeding(condition.bleeding_factor));
      let change: f32 = (bleeding * condition.bleeding_rate - condition.health_restore_rate) * seconds;

      if change != 0.0 {
        *losses.entry(id).or_default() += change;
      }
    }
  }

  /// Closes the wounds of each living creature over `game_step` by its wound healing rate a game second
  /// (`ChangeBleeding`), forgetting a creature whose wounds all closed.
  pub(crate) fn close_wounds(&mut self, objects: &ObjectRegistry, game_step: Duration) {
    let seconds: f32 = game_step.as_secs_f32();
    // Held apart from `self.wounds`, which closing writes.
    let configs: &HealthConfigs = &self.configs;

    self.wounds.retain(|id, wounds| {
      let is_alive: bool = objects
        .get_creatures()
        .get(*id)
        .is_some_and(|creature: &ObjectCreature| creature.health > 0.0);

      if let (true, Some(condition)) = (is_alive, Self::find_condition(configs, (*id, objects))) {
        wounds.close((condition.wound_healing_rate * seconds, condition.min_wound_size));
      }

      !wounds.is_empty()
    });
  }

  /// Returns the condition `configs` give creature `id`'s section; `None` for one without a creature section.
  fn find_condition<'a>(
    configs: &'a HealthConfigs,
    (id, objects): (ObjectId, &ObjectRegistry),
  ) -> Option<&'a CreatureCondition> {
    let section: &str = &objects.get_records().get(id)?.section;

    configs.get(section).map(|config| &config.condition)
  }
}
