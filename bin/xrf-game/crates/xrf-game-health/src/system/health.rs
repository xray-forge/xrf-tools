use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_attributes::AttributeValues;
use xrf_game_contract::Hit;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectItem, ObjectRegistry};
use xrf_game_world::{Online, Persistent, Store};

use crate::config::creature_visual_configs::CreatureVisualConfigs;
use crate::config::health_configs::HealthConfigs;
use crate::definition::creature_condition::CreatureCondition;
use crate::definition::creature_limp::CreatureLimp;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_death::CreatureDeath;
use crate::hit::creature_harm::CreatureHarm;
use crate::hit::health_overrides::HealthOverrides;
use crate::hit::last_hit::LastHit;
use crate::hooks::health_hooks::HealthHitModifier;
use crate::state::health_stores::HealthStores;
use crate::system::health_context::HealthContext;
use crate::wound::creature_wounds::CreatureWounds;

/// Health of the creatures under hits, wounds and time, as X-Ray's `CEntityAlive::Hit` and `CEntityCondition`.
///
/// A hit is weakened by rank, bone armour or hide, worn armour, immunity and the scale of its bone, and it opens a
/// wound. Online creatures bleed, close their wounds and regain health. A step then applies all changes of the tick
/// together, as `UpdateConditions` does, and spares a creature that still has its last chance.
#[derive(Clone, Copy, Debug)]
pub struct Health<'a> {
  configs: &'a HealthConfigs,
  overrides: Option<HealthOverrides<'a>>,
  visuals: &'a CreatureVisualConfigs,
  stores: &'a HealthStores,
}

impl<'a> Health<'a> {
  /// Lowest health of a creature (`MIN_HEALTH`).
  pub const MIN_HEALTH: f32 = -0.01;

  /// Highest health of a creature (`MAX_HEALTH`).
  pub const MAX_HEALTH: f32 = 1.0;

  /// Creates a view of health from the configs, the overrides of one creature, the visuals read so far and the state of
  /// the world.
  pub fn new(
    configs: &'a HealthConfigs,
    overrides: Option<HealthOverrides<'a>>,
    visuals: &'a CreatureVisualConfigs,
    stores: &'a HealthStores,
  ) -> Self {
    Self {
      configs,
      overrides,
      visuals,
      stores,
    }
  }

  /// Applies the tick's hits, instant changes, bleeding, radiation and healing to the creatures, and adds the damage
  /// and deaths to the context.
  ///
  /// Hits apply in order, and each wears the outfit and helmet before the next. The losses are then summed and applied
  /// in id order to living creatures only. Wounds close and radiation changes by the game time of the tick.
  pub fn step(time: &LoopTime, context: HealthContext<'_>) {
    let HealthContext {
      configs,
      overrides,
      visuals,
      stores,
      registry,
      attributes,
      hits,
      changes,
      objects,
      equipment,
      hooks,
      damages,
      deaths,
      random,
      game_step,
    } = context;
    let modify: &HealthHitModifier = hooks.after_hit_calcs.get();
    let mut harms: Vec<(&Hit, CreatureHarm)> = Vec::with_capacity(hits.len());
    let mut losses: BTreeMap<ObjectId, f32> = BTreeMap::new();

    for hit in hits {
      let values: AttributeValues<'_> = AttributeValues::new(registry, attributes.get(hit.target));
      let Some(harm) = Health::new(configs, overrides, visuals, stores).take(hit, objects, modify, equipment, values)
      else {
        continue;
      };

      // The wear applies before the next hit meets the same armour.
      for (item, wear) in &harm.wear {
        Self::wear(objects, *item, *wear);
      }

      *losses.entry(hit.target).or_default() += harm.lost;

      // The dead name nobody more, except one whose death is still to be told.
      if objects.is_alive(hit.target) || stores.killed.contains(hit.target) {
        let last: LastHit = LastHit {
          owner: hit.owner,
          weapon: hit.weapon,
        };

        stores.last_hits.insert(hit.target, last, time.tick);
      }

      harms.push((hit, harm));
    }

    Self::tell_killed(stores, &*objects, &mut *deaths);
    // Changes come before the tick's hits open their wounds, as an item use falls between X-Ray's frames.
    Self::take_changes(configs, &mut stores.wounds, changes, &mut losses, objects, time.tick);

    let opened: Vec<f32> = Self::open_wounds(&harms, &mut stores.wounds, objects, random, time.tick);

    Self::bleed(
      configs,
      &stores.wounds,
      registry,
      &*attributes,
      &mut losses,
      objects,
      game_step,
    );

    for (id, loss) in losses {
      let (Some(creature), Some(defined)) = (
        objects.get_creatures().get(id).copied(),
        objects
          .get_records()
          .get(id)
          .and_then(|record| configs.get(&record.entity)),
      ) else {
        continue;
      };

      // The dead lose no health, as X-Ray's `UpdateCondition` returns early. Their hits still land and are reported.
      if !creature.is_alive() {
        continue;
      }

      let condition: CreatureCondition = HealthOverrides::find(overrides, id).apply(&defined.health.condition);
      let left: ObjectCreature = ObjectCreature {
        health: Self::apply_loss(&mut stores.spared, id, loss, creature, &condition, time.tick, time.step),
      };

      objects.set_creature(id, left);

      if !left.is_alive() {
        deaths.push(Self::take_death(&mut stores.last_hits, id));
      }
    }

    Self::close_wounds(
      configs,
      &mut stores.wounds,
      registry,
      &*attributes,
      objects,
      game_step,
      time.tick,
    );
    // Radiation changes last, because X-Ray's `UpdateRadiation` harms by the radiation held when the tick began.
    Self::change_attributes(configs, registry, attributes, &harms, objects, game_step, time.tick);
    damages.extend(harms.into_iter().zip(opened).map(|((hit, harm), wound)| {
      CreatureDamage {
        hit: hit.clone(),
        lost: harm.lost,
        power_lost: harm.power_lost,
        wound,
        health: objects
          .get_creatures()
          .get(hit.target)
          .map_or(0.0, |creature| creature.health),
      }
    }));
    Self::forget_ended(&mut stores.spared, time.tick);
  }

  pub(crate) fn get_configs(&self) -> &'a HealthConfigs {
    self.configs
  }

  /// Returns the overrides of creature `id`, which change nothing for one that takes its hits by its own values.
  pub(crate) fn get_overrides(&self, id: ObjectId) -> HealthOverrides<'a> {
    HealthOverrides::find(self.overrides, id)
  }

  /// Returns the configs of the visuals read so far.
  pub fn get_visuals(&self) -> &'a CreatureVisualConfigs {
    self.visuals
  }

  /// Returns the tick until which creature `id` is spared, or `None` if it is not spared.
  pub(crate) fn get_spared_until(&self, id: ObjectId) -> Option<u64> {
    self.stores.spared.get(id).copied()
  }

  /// Returns the last hit on creature `id` since it came online, or `None` for one not hit or dead.
  pub(crate) fn get_last_hit(&self, id: ObjectId) -> Option<LastHit> {
    self.stores.last_hits.get(id).copied()
  }

  /// Returns the open wounds of creature `id`, or `None` for a creature without wounds.
  pub fn get_wounds(&self, id: ObjectId) -> Option<&'a CreatureWounds> {
    self.stores.wounds.get(id)
  }

  /// Lowers the condition of `item` by `wear`, down to 0 (`ChangeCondition`). An item without a row is left alone.
  fn wear(objects: &mut ObjectRegistry, item: ObjectId, wear: f32) {
    if let Some(row) = objects.get_items().get(item).copied() {
      objects.set_item(
        item,
        ObjectItem {
          condition: (row.condition - wear).clamp(0.0, 1.0),
        },
      );
    }
  }

  /// Reports the death of each creature in `killed` that still has no health, in id order, and clears the list.
  ///
  /// A creature without health at the start of the step dies here and not by its hits.
  fn tell_killed(stores: &mut HealthStores, objects: &ObjectRegistry, deaths: &mut Vec<CreatureDeath>) {
    let ids: Vec<ObjectId> = stores.killed.iter().map(|(id, _)| id).collect();

    for id in ids {
      stores.killed.remove(id);

      if objects
        .get_creatures()
        .get(id)
        .is_some_and(|creature| !creature.is_alive())
      {
        deaths.push(Self::take_death(&mut stores.last_hits, id));
      }
    }
  }

  /// Returns the death of creature `id` by its last hit, whose row it removes.
  fn take_death(last_hits: &mut Store<LastHit, Online>, id: ObjectId) -> CreatureDeath {
    let last: Option<LastHit> = last_hits.remove(id);

    CreatureDeath {
      creature: id,
      killer: last.map(|hit| hit.owner),
      weapon: last.and_then(|hit| hit.weapon),
    }
  }

  /// Applies the summed `loss` to the health of creature `id` and returns its new health (`UpdateConditions`).
  ///
  /// A spared creature loses nothing. A creature above its killing threshold whose loss would take it below zero is
  /// left at its last-chance health and spared for its invulnerable time. Health stays within its limits.
  fn apply_loss(
    spared: &mut Store<u64, Persistent>,
    id: ObjectId,
    loss: f32,
    creature: ObjectCreature,
    condition: &CreatureCondition,
    tick: u64,
    step: Duration,
  ) -> f32 {
    let mut health: f32 = creature.health;
    let is_spared: bool = spared.get(id).is_some_and(|until| tick <= *until);

    if !is_spared {
      if health > condition.killing_hit_threshold && health - loss < 0.0 {
        health = condition.last_chance_health;
        spared.insert(
          id,
          tick.saturating_add(Self::count_ticks(condition.get_invulnerable_time(), step)),
          tick,
        );
      } else {
        health -= loss;
      }
    }

    health.clamp(Self::MIN_HEALTH, Self::MAX_HEALTH)
  }

  /// Removes the times of `spared` that ended before `tick`.
  fn forget_ended(spared: &mut Store<u64, Persistent>, tick: u64) {
    let ended: Vec<ObjectId> = spared
      .iter()
      .filter(|(_, until)| **until < tick)
      .map(|(id, _)| id)
      .collect();

    for id in ended {
      spared.remove(id);
    }
  }

  /// Starts and ends the limp of online creatures by health and stamina (`CActorCondition::IsLimping`). It must run
  /// after the tick changed both.
  ///
  /// A limp starts when either value is below its start limit and ends when both are above their end limits.
  /// `find_stamina` gives a creature's stamina with its own limits.
  pub fn limp(
    configs: &HealthConfigs,
    stores: &mut HealthStores,
    objects: &ObjectRegistry,
    find_stamina: impl Fn(ObjectId) -> Option<(f32, CreatureLimp)>,
    tick: u64,
  ) {
    let limping: &mut Store<(), Online> = &mut stores.limping;

    for (id, _) in objects.get_online().iter() {
      let health: Option<(f32, CreatureLimp)> = objects
        .get_creatures()
        .get(id)
        .zip(Self::find_condition(configs, id, objects).and_then(|condition| condition.limp))
        .map(|(creature, limp)| (creature.health, limp));
      let conditions: [Option<(f32, CreatureLimp)>; 2] = [health, find_stamina(id)];
      let mut conditions = conditions.iter().flatten();

      if conditions.clone().any(|(value, limp)| *value < limp.begin) {
        if !limping.contains(id) {
          limping.insert(id, (), tick);
        }
      } else if conditions.all(|(value, limp)| *value > limp.end) {
        limping.remove(id);
      }
    }
  }

  /// Returns the ticks of length `step` that `span` lasts, rounded up, or 0 for a step without length.
  fn count_ticks(span: Duration, step: Duration) -> u64 {
    match step.as_nanos() {
      0 => 0,
      step => u64::try_from(span.as_nanos().div_ceil(step)).unwrap_or(u64::MAX),
    }
  }
}
