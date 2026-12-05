use std::collections::BTreeMap;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectLifecycle, StateDigest, StateHasher};

use crate::config::creature_condition::CreatureCondition;
use crate::config::creature_visual_configs::CreatureVisualConfigs;
use crate::config::health_configs::HealthConfigs;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_hit::CreatureHit;
use crate::system::health_context::HealthContext;

/// Every creature's health as hits take it, monolith's `CEntityAlive::Hit` and `CEntityCondition` for creatures with a
/// creature row and a creature section: each hit weakened by the creature's rank and bone armour or hide, its immunity and its bone's
/// scale, the tick's losses then applied together as `UpdateConditions` applies its delta, sparing a creature its last
/// chance where its condition grants one.
#[derive(Debug)]
pub struct Health {
  configs: Arc<HealthConfigs>,
  visuals: Arc<CreatureVisualConfigs>,
  /// The last tick each spared creature takes no harm until, past which harm reaches it again.
  spared: BTreeMap<ObjectId, u64>,
}

impl Health {
  /// Health no creature falls below (`MIN_HEALTH`).
  pub const MIN_HEALTH: f32 = -0.01;

  /// Health no creature rises above (`MAX_HEALTH`).
  pub const MAX_HEALTH: f32 = 1.0;

  /// Creates health over the sections' `configs` and what creatures' `visuals` give, sparing no creature.
  pub fn new(configs: Arc<HealthConfigs>, visuals: Arc<CreatureVisualConfigs>) -> Self {
    Self {
      configs,
      visuals,
      spared: BTreeMap::new(),
    }
  }

  pub(crate) fn get_configs(&self) -> &HealthConfigs {
    &self.configs
  }

  pub(crate) fn get_visuals(&self) -> &CreatureVisualConfigs {
    &self.visuals
  }

  /// Returns the last tick creature `id` is spared harm until; `None` when not spared.
  pub(crate) fn get_spared_until(&self, id: ObjectId) -> Option<u64> {
    self.spared.get(&id).copied()
  }

  /// Applies creature `id`'s summed `loss` to its health at `tick` as `UpdateConditions` does: nothing while spared;
  /// else a loss that would take a creature above its killing threshold below zero leaves it at its last-chance health
  /// and spares it its invulnerable time, and any other is taken whole; health is held within its bounds. Returns the
  /// health it stands at.
  fn apply_loss(
    &mut self,
    (id, loss): (ObjectId, f32),
    (creature, condition): (ObjectCreature, &CreatureCondition),
    (tick, step): (u64, Duration),
  ) -> f32 {
    let mut health: f32 = creature.health;
    let is_spared: bool = self.spared.get(&id).is_some_and(|until| tick <= *until);

    if !is_spared {
      if health > condition.killing_hit_threshold && health - loss < 0.0 {
        health = condition.last_chance_health;
        self.spared.insert(
          id,
          tick.saturating_add(Self::count_ticks(condition.invulnerable_time, step)),
        );
      } else {
        health -= loss;
      }
    }

    health.clamp(Self::MIN_HEALTH, Self::MAX_HEALTH)
  }

  /// Ticks of `step` a span of `span` lasts, a part of one counting whole; none for a step of no length.
  fn count_ticks(span: Duration, step: Duration) -> u64 {
    match step.as_nanos() {
      0 => 0,
      step => u64::try_from(span.as_nanos().div_ceil(step)).unwrap_or(u64::MAX),
    }
  }
}

impl StateDigest for Health {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      // Read from the tree at the game's start; no step writes them.
      configs: _,
      visuals: _,
      spared,
    } = self;

    spared.digest(hasher);
  }
}

impl LoopSystem for Health {
  /// No external commands: hits come from the systems striking.
  type Command = Infallible;
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = HealthContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: Infallible, (): ()) -> LoopOutcome<Infallible> {
    match command {}
  }

  /// Takes each hit's loss, in order, sums them by creature and applies the sums in id order, then tells what each hit
  /// took and the health its creature stands at. Spans that ended are forgotten.
  fn step(&mut self, time: &LoopTime, context: HealthContext<'_>) -> XrfResult<()> {
    let HealthContext {
      hits,
      objects,
      hooks,
      damages,
    } = context;
    let taken: Vec<(&CreatureHit, f32)> = hits
      .iter()
      .filter_map(|hit| Some((hit, self.take(hit, (objects, hooks))?)))
      .collect();
    let mut losses: BTreeMap<ObjectId, f32> = BTreeMap::new();

    for (hit, loss) in &taken {
      *losses.entry(hit.target).or_default() += loss;
    }

    // Held apart from `self`, which applying a loss writes.
    let configs: Arc<HealthConfigs> = Arc::clone(&self.configs);

    for (id, loss) in losses {
      let (Some(creature), Some(config)) = (
        objects.get_creatures().get(id).copied(),
        objects
          .get_records()
          .get(id)
          .and_then(|record| configs.get(&record.section)),
      ) else {
        continue;
      };
      let health: f32 = self.apply_loss((id, loss), (creature, &config.condition), (time.tick, time.step));

      objects.set_creature(id, ObjectCreature { health });
    }

    damages.extend(taken.into_iter().map(|(hit, lost)| {
      CreatureDamage {
        hit: hit.clone(),
        lost,
        health: objects
          .get_creatures()
          .get(hit.target)
          .map_or(0.0, |creature| creature.health),
      }
    }));
    self.spared.retain(|_, until| *until >= time.tick);

    Ok(())
  }

  /// Forgets the spans of released creatures.
  fn apply_deferred(&mut self, lifecycle: &ObjectLifecycle) {
    self.spared.retain(|id, _| !lifecycle.is_released(*id));
  }
}
