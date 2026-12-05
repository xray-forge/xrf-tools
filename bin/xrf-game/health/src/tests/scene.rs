use std::sync::Arc;
use std::time::Duration;

use xrf_game_hooks::HookRegistry;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTrader};
use xrf_spawn::ClsId;

use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_hit::CreatureHit;
use crate::hit::hit_kind::HitKind;
use crate::hooks::health_hooks::{HealthHitModifier, HealthHooks};
use crate::system::health::Health;
use crate::system::health_context::HealthContext;
use crate::tests::fixtures::configs;

/// Creatures of the fixture's sections at full health, stepped tick by tick.
pub(crate) struct Scene {
  pub(crate) health: Health,
  pub(crate) objects: ObjectRegistry,
  hooks: HookRegistry,
  time: LoopTime,
}

impl Scene {
  /// One tick: invulnerable time of a second lasts a hundred.
  pub(crate) const STEP: Duration = Duration::from_millis(10);

  pub(crate) fn new() -> Self {
    Self {
      health: Health::new(Arc::new(configs())),
      objects: ObjectRegistry::default(),
      hooks: HealthHooks::of_defaults().expect("registered"),
      time: LoopTime::new(Self::STEP),
    }
  }

  /// Adds a creature of `section` and `class` at full health.
  pub(crate) fn add(&mut self, (section, class): (&str, ClsId)) -> ObjectId {
    let id: ObjectId = self
      .objects
      .create(
        ObjectRecord {
          section: String::from(section),
          name: String::from(section),
          class,
          position: Default::default(),
          direction: Default::default(),
          game_vertex: Some(0),
          level_vertex: Some(0),
          story_id: None,
          spawn_id: ObjectRecord::NO_SPAWN_ID,
          switching: ObjectSwitching::ByDistance,
        },
        Some(0),
      )
      .expect("created");

    self.objects.set_creature(id, ObjectCreature { health: 1.0 });

    id
  }

  /// Adds a stalker of `rank`.
  pub(crate) fn add_stalker(&mut self, rank: i32) -> ObjectId {
    let id: ObjectId = self.add(("stalker", ClsId::AiStlS));

    self.objects.set_trader(
      id,
      ObjectTrader {
        profile: String::from("stalker"),
        character: None,
        rank: Some(rank),
        reputation: None,
      },
    );

    id
  }

  pub(crate) fn get_health(&self, id: ObjectId) -> f32 {
    self.objects.get_creatures().get(id).expect("a creature").health
  }

  /// Makes every hit strike with `power`.
  pub(crate) fn set_hit_power(&mut self, power: f32) {
    self
      .hooks
      .replace(
        HealthHooks::HIT.name,
        Arc::new(move |_: &ObjectRegistry, _: &CreatureHit, _: f32| -> f32 { power }) as Arc<HealthHitModifier>,
      )
      .expect("replaced");
  }

  /// Steps a tick taking `hits`, returning what each took.
  pub(crate) fn step(&mut self, hits: &[CreatureHit]) -> Vec<CreatureDamage> {
    let mut damages: Vec<CreatureDamage> = Vec::new();

    self
      .health
      .step(
        &self.time,
        HealthContext {
          hits,
          objects: &mut self.objects,
          hooks: &self.hooks,
          damages: &mut damages,
        },
      )
      .expect("stepped");
    self.time.tick += 1;

    damages
  }

  /// Steps `count` ticks taking no hits.
  pub(crate) fn wait(&mut self, count: u64) {
    for _ in 0..count {
      self.step(&[]);
    }
  }
}

/// A bullet of `power` and `armor_piercing` on `target`'s `bone`, which the target shot itself, as no test asks who.
pub(crate) fn bullet(target: ObjectId, bone: Option<&str>, (power, armor_piercing): (f32, f32)) -> CreatureHit {
  CreatureHit {
    target,
    owner: target,
    bone: bone.map(String::from),
    kind: HitKind::FireWound,
    power,
    armor_piercing,
  }
}
