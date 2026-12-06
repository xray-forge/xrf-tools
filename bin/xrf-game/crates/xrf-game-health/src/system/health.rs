use std::collections::BTreeMap;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_combat::Hit;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{
  ObjectCreature, ObjectId, ObjectItem, ObjectLifecycle, ObjectRegistry, StateDigest, StateHasher,
};

use crate::config::creature_condition::CreatureCondition;
use crate::config::creature_visual_config::CreatureVisualConfig;
use crate::config::creature_visual_configs::CreatureVisualConfigs;
use crate::config::health_configs::HealthConfigs;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_harm::CreatureHarm;
use crate::hooks::health_hooks::{HealthHitModifier, HealthHooks};
use crate::system::health_context::HealthContext;
use crate::wound::creature_wounds::CreatureWounds;

/// Every creature's health as hits and wounds take it, monolith's `CEntityAlive::Hit` and `CEntityCondition` for
/// creatures with a creature row and a creature section: each hit weakened by the creature's rank and bone armour or
/// hide, the outfit and helmet it wears, which it wears in turn, its immunity and its bone's scale, opening a wound
/// where it cuts; an online creature bleeding by its wounds, which close, and regaining health; the tick's losses then
/// applied together as `UpdateConditions` applies its delta, sparing a creature its last chance where its condition
/// grants one.
#[derive(Debug)]
pub struct Health {
  pub(super) configs: Arc<HealthConfigs>,
  /// What each visual read so far gives its creatures' hits, given as creatures wearing a new one come online.
  visuals: CreatureVisualConfigs,
  /// The last tick each spared creature takes no harm until, past which harm reaches it again.
  spared: BTreeMap<ObjectId, u64>,
  /// Each wounded online creature's open wounds.
  pub(super) wounds: BTreeMap<ObjectId, CreatureWounds>,
}

impl Health {
  /// Health no creature falls below (`MIN_HEALTH`).
  pub const MIN_HEALTH: f32 = -0.01;

  /// Health no creature rises above (`MAX_HEALTH`).
  pub const MAX_HEALTH: f32 = 1.0;

  /// Creates health over the sections' `configs`, knowing no visual and sparing no creature.
  pub fn new(configs: Arc<HealthConfigs>) -> Self {
    Self {
      configs,
      visuals: CreatureVisualConfigs::default(),
      spared: BTreeMap::new(),
      wounds: BTreeMap::new(),
    }
  }

  pub(crate) fn get_configs(&self) -> &HealthConfigs {
    &self.configs
  }

  /// Returns what each visual read so far gives its creatures' hits.
  pub fn get_visuals(&self) -> &CreatureVisualConfigs {
    &self.visuals
  }

  /// Gives visual `visual` what its `config` gives, read from the visual's user data as a creature wearing it came
  /// online.
  pub fn insert_visual(&mut self, visual: &str, config: &Arc<CreatureVisualConfig>) {
    self.visuals.insert(visual, config);
  }

  /// Returns the last tick creature `id` is spared harm until; `None` when not spared.
  pub(crate) fn get_spared_until(&self, id: ObjectId) -> Option<u64> {
    self.spared.get(&id).copied()
  }

  /// Returns creature `id`'s open wounds; `None` for one with none.
  pub fn get_wounds(&self, id: ObjectId) -> Option<&CreatureWounds> {
    self.wounds.get(&id)
  }

  /// Wears `item`'s condition by `wear`, held between broken and new (`ChangeCondition`); nothing for an item with no
  /// row.
  fn wear(objects: &mut ObjectRegistry, (item, wear): (ObjectId, f32)) {
    if let Some(row) = objects.get_items().get(item).copied() {
      objects.set_item(
        item,
        ObjectItem {
          condition: (row.condition - wear).clamp(0.0, 1.0),
        },
      );
    }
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
      // Read from the tree, at the game's start or as a creature wearing a new visual comes online; no step writes
      // them.
      configs: _,
      visuals: _,
      spared,
      wounds,
    } = self;

    spared.digest(hasher);
    wounds.digest(hasher);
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

  /// Takes each hit's loss, in order, wearing the outfit and helmet it met before the next hit, opens its wound, adds
  /// what each online creature bleeds and regains over the tick's game time, applies the sums in id order and closes
  /// wounds by that time, then tells what each hit took and opened and the health its creature stands at. Spans that
  /// ended are forgotten.
  fn step(&mut self, time: &LoopTime, context: HealthContext<'_>) -> XrfResult<()> {
    let HealthContext {
      hits,
      objects,
      equipment,
      hooks,
      damages,
      random,
      game_step,
    } = context;
    // Read before anything is written, so a missing hook faults the step whole.
    let modify: Arc<HealthHitModifier> = hooks.get(&HealthHooks::HIT)?;
    let mut harms: Vec<(&Hit, CreatureHarm)> = Vec::with_capacity(hits.len());
    let mut losses: BTreeMap<ObjectId, f32> = BTreeMap::new();

    for hit in hits {
      let Some(harm) = self.take(hit, (objects, &*modify, equipment)) else {
        continue;
      };

      // Worn before the next hit meets it, as each hit wears it in turn.
      for (item, wear) in &harm.wear {
        Self::wear(objects, (*item, *wear));
      }

      *losses.entry(hit.target).or_default() += harm.lost;
      harms.push((hit, harm));
    }

    let opened: Vec<f32> = self.open_wounds(&harms, (objects, random, time.tick));

    self.bleed(&mut losses, (objects, game_step));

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

    self.close_wounds(objects, game_step);
    damages.extend(harms.into_iter().zip(opened).map(|((hit, harm), wound)| {
      CreatureDamage {
        hit: hit.clone(),
        lost: harm.lost,
        wound,
        health: objects
          .get_creatures()
          .get(hit.target)
          .map_or(0.0, |creature| creature.health),
      }
    }));
    self.spared.retain(|_, until| *until >= time.tick);

    Ok(())
  }

  /// Forgets the spans of released creatures, and the wounds of those released or gone offline, as an offline creature
  /// keeps no condition.
  fn apply_deferred(&mut self, lifecycle: &ObjectLifecycle) {
    self.spared.retain(|id, _| !lifecycle.is_released(*id));
    self
      .wounds
      .retain(|id, _| !lifecycle.is_released(*id) && !lifecycle.is_offline(*id));
  }
}
