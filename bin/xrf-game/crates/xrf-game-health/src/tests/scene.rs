use std::sync::Arc;
use std::time::Duration;

use xrf_game_attributes::{
  AttributeAggregate, AttributeId, AttributeModifier, AttributeRegistry, AttributeValues, CreatureAttributeChange,
  CreatureAttributes, ModifierOperation,
};
use xrf_game_contract::{Hit, HitKind};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{
  ObjectCreature, ObjectId, ObjectItem, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTrader, ObjectVisual,
};
use xrf_game_world::{Online, RandomStreams, Store};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::config::creature_visual_configs::CreatureVisualConfigs;
use crate::config::health_configs::HealthConfigs;
use crate::definition::creature_limp::CreatureLimp;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_damage_model::CreatureDamageModel;
use crate::hit::creature_death::CreatureDeath;
use crate::hooks::health_hooks::{HealthHitModifier, HealthHooks};
use crate::state::health_stores::HealthStores;
use crate::system::health::Health;
use crate::system::health_context::HealthContext;
use crate::tests::fixtures::{configs, visual};
use crate::tests::scene_equipment::SceneEquipment;
use crate::tests::scene_worn::SceneWorn;
use crate::wound::creature_wounds::CreatureWounds;

/// Online creatures of the fixture's sections at full health, stepped tick by tick, game time standing still unless a
/// test runs it, so only a test of bleeding bleeds.
pub(crate) struct Scene {
  configs: HealthConfigs,
  visuals: CreatureVisualConfigs,
  pub(crate) stores: HealthStores,
  registry: AttributeRegistry,
  attributes: Store<CreatureAttributes, Online>,
  /// Instant attribute changes the next step takes.
  changes: Vec<CreatureAttributeChange>,
  /// Every creature a step took from alive to dead, in order.
  pub(crate) deaths: Vec<CreatureDeath>,
  pub(crate) objects: ObjectRegistry,
  equipment: SceneEquipment,
  hooks: HealthHooks,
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
      configs: configs(),
      visuals: CreatureVisualConfigs::default(),
      stores: HealthStores::default(),
      registry: AttributeRegistry::default(),
      attributes: Store::default(),
      changes: Vec::new(),
      deaths: Vec::new(),
      objects: ObjectRegistry::default(),
      equipment: SceneEquipment::default(),
      hooks: HealthHooks::default(),
      random: RandomStreams::new(Self::SEED),
      time: LoopTime::new(Self::STEP),
      time_factor: 0.0,
    }
  }

  /// Adds a creature of `section` and `class` at full health, online.
  pub(crate) fn add(&mut self, section: &str, class: ClsId) -> ObjectId {
    let id: ObjectId = self.create(section, class);

    self.objects.set_creature(id, ObjectCreature { health: 1.0 });
    self.objects.bring_online(id, 0);

    id
  }

  /// Puts on `wearer` a new outfit of `outfit` and a new helmet of `helmet`, each item of its section at whole
  /// condition, returning them.
  pub(crate) fn wear(&mut self, wearer: ObjectId, outfit: Option<&str>, helmet: Option<&str>) -> SceneWorn {
    let mut create = |section: &str| {
      let item: ObjectId = self.create(section, ClsId::EStlk);

      self.objects.set_item(item, ObjectItem { condition: 1.0 });

      item
    };
    let worn: SceneWorn = SceneWorn {
      outfit: outfit.map(&mut create),
      helmet: helmet.map(&mut create),
    };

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
    Health::new(&self.configs, &self.visuals, &self.stores)
      .get_damage_model(id, &self.objects, &self.equipment)
      .expect("a model")
  }

  /// Returns creature `id`'s open wounds; `None` for one with none.
  pub(crate) fn get_wounds(&self, id: ObjectId) -> Option<&CreatureWounds> {
    Health::new(&self.configs, &self.visuals, &self.stores).get_wounds(id)
  }

  /// Creates an object of `section` and `class` with no row but its record.
  fn create(&mut self, section: &str, class: ClsId) -> ObjectId {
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
    let id: ObjectId = self.add("stalker", ClsId::AiStlS);

    self.objects.set_trader(
      id,
      ObjectTrader {
        profile: String::from("stalker"),
        character: None,
        rank: Some(rank),
        reputation: None,
        is_infinite_ammo: true,
      },
    );

    id
  }

  /// Dresses creature `id` in a visual of its own carrying `user_data`.
  pub(crate) fn set_visual(&mut self, id: ObjectId, user_data: &str) {
    let name: String = format!("visual_{}", id.get_index());

    self.visuals.insert(&name, &Arc::new(visual(user_data).0));
    self.objects.set_visual(id, ObjectVisual { name: Arc::from(name) });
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
      .after_hit_calcs
      .replace(Arc::new(move |_: &ObjectRegistry, _: &Hit, _: f32| -> f32 { power }) as Arc<HealthHitModifier>);
  }

  /// Returns creature `id`'s current value of stored `attribute`.
  pub(crate) fn get_attribute(&self, id: ObjectId, attribute: AttributeId) -> f32 {
    AttributeValues::new(&self.registry, self.attributes.get(id)).get_value(attribute)
  }

  /// Sets creature `id`'s base of stored `attribute`.
  pub(crate) fn set_attribute(&mut self, id: ObjectId, attribute: AttributeId, value: f32) {
    self.change_attributes(id, |row, registry| {
      row.set_base(attribute, value, registry);
    });
  }

  /// Puts on creature `id` a modifier adding `magnitude` to `attribute`, as an effect would.
  pub(crate) fn boost(&mut self, id: ObjectId, attribute: AttributeId, magnitude: f32) {
    let mut aggregate: AttributeAggregate = AttributeAggregate::new(attribute);

    aggregate.add_modifier(
      &AttributeModifier {
        attribute,
        operation: ModifierOperation::Add,
        magnitude,
      },
      1,
    );
    self.change_attributes(id, |row, _| row.set_aggregates(vec![aggregate]));
  }

  /// Runs `change` on creature `id`'s attribute row, put in where it has none.
  fn change_attributes(&mut self, id: ObjectId, change: impl FnOnce(&mut CreatureAttributes, &AttributeRegistry)) {
    if !self.attributes.contains(id) {
      self
        .attributes
        .insert(id, CreatureAttributes::default(), self.time.tick);
    }

    if let Some(mut row) = self.attributes.get_mut(id, self.time.tick) {
      change(&mut row, &self.registry);
    }
  }

  /// Has the next step take an instant change of `amount` to `creature`'s `attribute`.
  pub(crate) fn change(&mut self, creature: ObjectId, attribute: AttributeId, amount: f32) {
    self.changes.push(CreatureAttributeChange {
      creature,
      attribute,
      amount,
    });
  }

  /// Steps a tick taking `hits`, returning what each took.
  pub(crate) fn step(&mut self, hits: &[Hit]) -> Vec<CreatureDamage> {
    let mut damages: Vec<CreatureDamage> = Vec::new();

    Health::step(
      &self.time,
      HealthContext {
        configs: &self.configs,
        visuals: &self.visuals,
        stores: &mut self.stores,
        registry: &self.registry,
        attributes: &mut self.attributes,
        hits,
        changes: &self.changes,
        objects: &mut self.objects,
        equipment: &self.equipment,
        hooks: &self.hooks,
        damages: &mut damages,
        deaths: &mut self.deaths,
        random: &mut self.random,
        game_step: Self::STEP.mul_f32(self.time_factor),
      },
    );
    self.changes.clear();
    self.time.tick += 1;

    damages
  }

  /// Has every creature limp by its health and a stamina of `stamina`, which has it limp from below 0.18 until above
  /// 0.29.
  pub(crate) fn limp(&mut self, stamina: f32) {
    let limp: CreatureLimp = CreatureLimp { begin: 0.18, end: 0.29 };

    Health::limp(
      &self.configs,
      &mut self.stores,
      &self.objects,
      |_| Some((stamina, limp)),
      self.time.tick,
    );
  }

  /// Steps `count` ticks taking no hits.
  pub(crate) fn wait(&mut self, count: u64) {
    for _ in 0..count {
      self.step(&[]);
    }
  }
}

/// A bullet of `power` and `armor_piercing` on `target`'s `bone`, which the target shot itself, as no test asks who.
pub(crate) fn bullet(target: ObjectId, bone: Option<&str>, power: f32, armor_piercing: f32) -> Hit {
  Hit {
    target,
    owner: target,
    weapon: None,
    bone: bone.map(String::from),
    kind: HitKind::FireWound,
    power,
    armor_piercing,
    direction: Vec3::ZERO,
    impulse: 0.0,
  }
}
