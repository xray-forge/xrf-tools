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
use crate::hooks::health_hooks::HealthHitModifier;
use crate::state::health_stores::HealthStores;
use crate::system::health_context::HealthContext;
use crate::wound::creature_wounds::CreatureWounds;

/// Every creature's health as hits and wounds take it, X-Ray's `CEntityAlive::Hit` and `CEntityCondition` for creatures
/// with a creature row and a creature section: each hit weakened by the creature's rank and bone armour or hide, the
/// outfit and helmet it wears, which it wears in turn, its immunity and its bone's scale, opening a wound where it
/// cuts; an online creature bleeding by its wounds, which close, and regaining health; the tick's losses then applied
/// together as `UpdateConditions` applies its delta, sparing a creature its last chance where its condition grants one.
/// The rules keep no state: this reads the creatures' definitions, the visuals' configs and the world's spans and
/// wounds, and a step writes the world.
#[derive(Clone, Copy, Debug)]
pub struct Health<'a> {
  configs: &'a HealthConfigs,
  visuals: &'a CreatureVisualConfigs,
  stores: &'a HealthStores,
}

impl<'a> Health<'a> {
  /// Health no creature falls below (`MIN_HEALTH`).
  pub const MIN_HEALTH: f32 = -0.01;

  /// Health no creature rises above (`MAX_HEALTH`).
  pub const MAX_HEALTH: f32 = 1.0;

  /// Reads health by the game's `configs` and the `visuals` read so far over the world's spans and wounds.
  pub fn new(configs: &'a HealthConfigs, visuals: &'a CreatureVisualConfigs, stores: &'a HealthStores) -> Self {
    Self {
      configs,
      visuals,
      stores,
    }
  }

  /// Takes each hit's loss, in order, wearing the outfit and helmet it met before the next hit, takes each instant
  /// change to health and wounds (health a regain or loss, wounds closing at once), opens each hit's wound, adds what
  /// each online creature bleeds, its radiation harms, and it regains over the tick's game time, applies the sums in
  /// id order to the living alone, closes wounds by that time and changes radiation by it and the hits, then tells
  /// what each hit took and opened and the health its creature stands at, and each creature set to no health since the
  /// last step, then each the step took from alive to dead. Spans that ended are forgotten.
  pub fn step(time: &LoopTime, context: HealthContext<'_>) {
    let HealthContext {
      configs,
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
    let mut last_hits: BTreeMap<ObjectId, &Hit> = BTreeMap::new();

    for hit in hits {
      let values: AttributeValues<'_> = AttributeValues::new(registry, attributes.get(hit.target));
      let Some(harm) = Health::new(configs, visuals, stores).take(hit, objects, modify, equipment, values) else {
        continue;
      };

      // Worn before the next hit meets it, as each hit wears it in turn.
      for (item, wear) in &harm.wear {
        Self::wear(objects, *item, *wear);
      }

      *losses.entry(hit.target).or_default() += harm.lost;
      last_hits.insert(hit.target, hit);
      harms.push((hit, harm));
    }

    Self::tell_killed(&mut stores.killed, &*objects, &last_hits, &mut *deaths);
    // Before the tick's hits open their wounds, as a use comes between frames.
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
          .and_then(|record| configs.get(&record.section)),
      ) else {
        continue;
      };

      // The dead take no loss, as `UpdateCondition` returns at no health; their hits still land and are told.
      if !creature.is_alive() {
        continue;
      }

      let left: ObjectCreature = ObjectCreature {
        health: Self::apply_loss(
          &mut stores.spared,
          id,
          loss,
          creature,
          &defined.health.condition,
          time.tick,
          time.step,
        ),
      };

      objects.set_creature(id, left);

      if !left.is_alive() {
        let last: Option<&&Hit> = last_hits.get(&id);

        deaths.push(CreatureDeath {
          creature: id,
          killer: last.map(|hit| hit.owner),
          weapon: last.and_then(|hit| hit.weapon),
        });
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
    // After the losses, as `UpdateRadiation` harms by what the creature held as the tick began.
    Self::irradiate(configs, registry, attributes, &harms, objects, game_step, time.tick);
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

  /// Returns what each visual read so far gives its creatures' hits.
  pub fn get_visuals(&self) -> &'a CreatureVisualConfigs {
    self.visuals
  }

  /// Returns the last tick creature `id` is spared harm until; `None` when not spared.
  pub(crate) fn get_spared_until(&self, id: ObjectId) -> Option<u64> {
    self.stores.spared.get(id).copied()
  }

  /// Returns creature `id`'s open wounds; `None` for one with none.
  pub fn get_wounds(&self, id: ObjectId) -> Option<&'a CreatureWounds> {
    self.stores.wounds.get(id)
  }

  /// Wears `item`'s condition by `wear`, held between broken and new (`ChangeCondition`); nothing for an item with no
  /// row.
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

  /// Tells the death of each creature in `killed` still without health, in id order, its killer the owner of the tick's
  /// last hit on it as the engine takes who hit it last, and forgets them all. A creature with no health left at the
  /// step's start takes no other death from its hits.
  fn tell_killed(
    killed: &mut Store<u64, Persistent>,
    objects: &ObjectRegistry,
    last_hits: &BTreeMap<ObjectId, &Hit>,
    deaths: &mut Vec<CreatureDeath>,
  ) {
    let ids: Vec<ObjectId> = killed.iter().map(|(id, _)| id).collect();

    for id in ids {
      killed.remove(id);

      if objects
        .get_creatures()
        .get(id)
        .is_some_and(|creature| !creature.is_alive())
      {
        let last: Option<&&Hit> = last_hits.get(&id);

        deaths.push(CreatureDeath {
          creature: id,
          killer: last.map(|hit| hit.owner),
          weapon: last.and_then(|hit| hit.weapon),
        });
      }
    }
  }

  /// Applies creature `id`'s summed `loss` to its health at `tick` as `UpdateConditions` does: nothing while `spared`
  /// says so; else a loss that would take a creature above its killing threshold below zero leaves it at its
  /// last-chance health and spares it its invulnerable time, and any other is taken whole; health is held within its
  /// bounds. Returns the health it stands at.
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

  /// Forgets the spans of `spared` that ended before `tick`.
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

  /// Starts the limp of each online creature whose health, or whose stamina as `find_stamina` tells it with its own
  /// thresholds, stands below where a limp begins, and ends it once both stand above where it ends
  /// (`CActorCondition::IsLimping`); between the two each keeps as it was. Runs once the tick changed both.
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

  /// Ticks of `step` a span of `span` lasts, a part of one counting whole; none for a step of no length.
  fn count_ticks(span: Duration, step: Duration) -> u64 {
    match step.as_nanos() {
      0 => 0,
      step => u64::try_from(span.as_nanos().div_ceil(step)).unwrap_or(u64::MAX),
    }
  }
}
