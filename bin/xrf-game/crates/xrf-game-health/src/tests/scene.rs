use std::sync::Arc;
use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_hooks::HookRegistry;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::{
  ObjectCreature, ObjectId, ObjectItem, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTrader,
};
use xrf_game_world::RandomStreams;
use xrf_spawn::ClsId;

use crate::config::creature_visual_configs::CreatureVisualConfigs;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_damage_model::CreatureDamageModel;
use crate::hit::creature_hit::CreatureHit;
use crate::hit::hit_kind::HitKind;
use crate::hooks::health_hooks::{HealthHitModifier, HealthHooks};
use crate::system::health::Health;
use crate::system::health_context::HealthContext;
use crate::tests::fixtures::{configs, visual};
use crate::tests::scene_equipment::SceneEquipment;

/// Online creatures of the fixture's sections at full health, stepped tick by tick, game time standing still unless a
/// test runs it, so only a test of bleeding bleeds.
pub(crate) struct Scene {
  pub(crate) health: Health,
  pub(crate) objects: ObjectRegistry,
  visuals: CreatureVisualConfigs,
  equipment: SceneEquipment,
  hooks: HookRegistry,
  /// The game's random streams sizing wounds.
  random: RandomStreams,
  time: LoopTime,
  /// Game seconds a simulated second.
  time_factor: f32,
}

impl Scene {
  /// One tick: invulnerable time of a second lasts a hundred.
  pub(crate) const STEP: Duration = Duration::from_millis(10);

  /// The game seed keying wounds' draws.
  const SEED: u64 = 7;

  pub(crate) fn new() -> Self {
    Self {
      health: Health::new(Arc::new(configs()), Arc::default()),
      objects: ObjectRegistry::default(),
      visuals: CreatureVisualConfigs::default(),
      equipment: SceneEquipment::default(),
      hooks: HealthHooks::of_defaults().expect("registered"),
      random: RandomStreams::new(Self::SEED),
      time: LoopTime::new(Self::STEP),
      time_factor: 0.0,
    }
  }

  /// Adds a creature of `section` and `class` at full health, online.
  pub(crate) fn add(&mut self, (section, class): (&str, ClsId)) -> ObjectId {
    let id: ObjectId = self.create((section, class));

    self.objects.set_creature(id, ObjectCreature { health: 1.0 });
    self.objects.bring_online(id, 0);

    id
  }

  /// Puts on `wearer` a new outfit of `outfit` and a new helmet of `helmet`, each item of its section at whole
  /// condition, returning their ids.
  pub(crate) fn wear(
    &mut self,
    wearer: ObjectId,
    (outfit, helmet): (Option<&str>, Option<&str>),
  ) -> (Option<ObjectId>, Option<ObjectId>) {
    let mut create = |section: &str| {
      let item: ObjectId = self.create((section, ClsId::EStlk));

      self.objects.set_item(item, ObjectItem { condition: 1.0 });

      item
    };
    let worn: (Option<ObjectId>, Option<ObjectId>) = (outfit.map(&mut create), helmet.map(&mut create));

    self.equipment.worn.insert(wearer, worn);

    worn
  }

  /// Returns item `id`'s condition.
  pub(crate) fn get_condition(&self, id: ObjectId) -> f32 {
    self.objects.get_items().get(id).expect("an item").condition
  }

  /// Sets item `id`'s condition.
  pub(crate) fn set_condition(&mut self, id: ObjectId, condition: f32) {
    self.objects.set_item(id, ObjectItem { condition });
  }

  /// Returns what weighs creature `id`'s hits now.
  pub(crate) fn get_damage_model(&self, id: ObjectId) -> CreatureDamageModel<'_> {
    self
      .health
      .get_damage_model(id, (&self.objects, &self.equipment))
      .expect("a model")
  }

  /// Creates an object of `section` and `class` with no row but its record.
  fn create(&mut self, (section, class): (&str, ClsId)) -> ObjectId {
    self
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
      .expect("created")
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

  /// Gives creature `id` a visual of `user_data`, starting health anew over every visual given so far, before any
  /// step.
  pub(crate) fn set_visual(&mut self, id: ObjectId, user_data: &str) {
    self.visuals.insert(id, &Arc::new(visual(user_data).0));
    self.health = Health::new(Arc::new(configs()), Arc::new(self.visuals.clone()));
  }

  pub(crate) fn get_health(&self, id: ObjectId) -> f32 {
    self.objects.get_creatures().get(id).expect("a creature").health
  }

  /// Sets creature `id`'s health.
  pub(crate) fn set_health(&mut self, id: ObjectId, health: f32) {
    self.objects.set_creature(id, ObjectCreature { health });
  }

  /// Makes game time run `factor` game seconds a simulated second.
  pub(crate) fn set_time_factor(&mut self, factor: f32) {
    self.time_factor = factor;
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

  /// Calls `hooks` from the next step on in place of the defaults.
  pub(crate) fn set_hooks(&mut self, hooks: HookRegistry) {
    self.hooks = hooks;
  }

  /// Steps a tick taking `hits`, returning what each took.
  pub(crate) fn step(&mut self, hits: &[CreatureHit]) -> Vec<CreatureDamage> {
    self.try_step(hits).expect("stepped")
  }

  /// Steps a tick taking `hits`, returning what each took or the step's error.
  pub(crate) fn try_step(&mut self, hits: &[CreatureHit]) -> XrfResult<Vec<CreatureDamage>> {
    let mut damages: Vec<CreatureDamage> = Vec::new();

    self.health.step(
      &self.time,
      HealthContext {
        hits,
        objects: &mut self.objects,
        equipment: &self.equipment,
        hooks: &self.hooks,
        damages: &mut damages,
        random: &mut self.random,
        game_step: Self::STEP.mul_f32(self.time_factor),
      },
    )?;
    self.time.tick += 1;

    Ok(damages)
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
