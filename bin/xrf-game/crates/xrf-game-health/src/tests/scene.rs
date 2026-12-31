use std::sync::Arc;
use std::time::Duration;

use xrf_game_attributes::{
  AttributeAggregate, AttributeId, AttributeModifier, AttributeRegistry, AttributeSources, AttributeValues,
  CreatureAttributeChange, CreatureAttributes, ModifierOperation,
};
use xrf_game_contract::Hit;
use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{
  EntityName, ObjectCreature, ObjectId, ObjectItem, ObjectLifecycle, ObjectRecord, ObjectRegistry, ObjectSwitching,
  ObjectTrader, ObjectVisual,
};
use xrf_game_world::{Online, RandomStreams, Store};
use xrf_math::glam::Vec3;

use crate::config::health_configs::HealthConfigs;
use crate::damage::damage_rule::DamageRule;
use crate::definition::creature_limp::CreatureLimp;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_damage_model::CreatureDamageModel;
use crate::hit::creature_death::CreatureDeath;
use crate::hit::creature_harm::CreatureHarm;
use crate::hit::health_overrides::HealthOverrides;
use crate::hooks::health_hooks::{HealthHitModifier, HealthHooks};
use crate::state::health_stores::HealthStores;
use crate::system::health::Health;
use crate::system::health_context::HealthContext;
use crate::tests::fixtures::{attributes, configs, find_damage_type};
use crate::tests::scene_equipment::SceneEquipment;
use crate::tests::scene_modifiers::SceneModifiers;
use crate::tests::scene_worn::SceneWorn;
use crate::wound::creature_wounds::CreatureWounds;

pub(crate) struct Scene {
  configs: HealthConfigs,
  pub(crate) overrides: Option<HealthOverrides<'static>>,
  pub(crate) stores: HealthStores,
  registry: AttributeRegistry,
  attributes: Store<CreatureAttributes, Online>,
  changes: Vec<CreatureAttributeChange>,
  pub(crate) deaths: Vec<CreatureDeath>,
  pub(crate) objects: ObjectRegistry,
  equipment: SceneEquipment,
  modifiers: SceneModifiers,
  hooks: HealthHooks,
  random: RandomStreams,
  time: LoopTime,
  time_factor: f32,
}

impl Scene {
  pub(crate) const STEP: Duration = Duration::from_millis(10);

  const SEED: u64 = 7;

  pub(crate) fn new() -> Self {
    Self::with_configs(configs())
  }

  pub(crate) fn with_configs(configs: HealthConfigs) -> Self {
    Self {
      configs,
      overrides: None,
      stores: HealthStores::default(),
      registry: attributes(),
      attributes: Store::default(),
      changes: Vec::new(),
      deaths: Vec::new(),
      objects: ObjectRegistry::default(),
      equipment: SceneEquipment::default(),
      modifiers: SceneModifiers::default(),
      hooks: HealthHooks::default(),
      random: RandomStreams::new(Self::SEED),
      time: LoopTime::new(Self::STEP),
      time_factor: 0.0,
    }
  }

  pub(crate) fn add(&mut self, entity: &str) -> ObjectId {
    let id: ObjectId = self.create(entity);

    self.objects.set_creature(id, ObjectCreature { health: 1.0 });
    self.objects.bring_online(id, 0);

    id
  }

  pub(crate) fn wear(&mut self, wearer: ObjectId, outfit: Option<&str>, helmet: Option<&str>) -> SceneWorn {
    let mut create = |entity: &str| {
      let item: ObjectId = self.create(entity);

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

  pub(crate) fn get_condition(&self, id: ObjectId) -> f32 {
    self.objects.get_items().get(id).expect("an item").condition
  }

  pub(crate) fn set_condition(&mut self, id: ObjectId, condition: f32) {
    self.objects.set_item(id, ObjectItem { condition });
  }

  pub(crate) fn get_damage_model(&self, id: ObjectId) -> CreatureDamageModel<'_> {
    Health::new(&self.configs, self.overrides, &self.stores)
      .get_damage_model(id, &self.objects, &self.equipment)
      .expect("a model")
  }

  /// Returns the effect of `hit` as one of the damage type at `index` of the scene's types.
  pub(crate) fn weigh(&self, index: usize, hit: &Hit) -> CreatureHarm {
    let rule: &DamageRule = self.configs.get_rules().iter().nth(index).expect("a damage type");

    self.get_damage_model(hit.target).weigh(
      rule,
      hit,
      &self.objects,
      &AttributeValues::new(&self.registry, self.attributes.get(hit.target)),
      |power| self.hooks.after_hit_calcs.get()(&self.objects, hit, power),
    )
  }

  pub(crate) fn preview(&self, hit: &Hit) -> CreatureHarm {
    Health::new(&self.configs, self.overrides, &self.stores)
      .preview(
        hit,
        &self.objects,
        &self.equipment,
        &AttributeValues::new(&self.registry, self.attributes.get(hit.target)),
      )
      .expect("a creature")
  }

  pub(crate) fn get_wounds(&self, id: ObjectId) -> Option<&CreatureWounds> {
    Health::new(&self.configs, self.overrides, &self.stores).get_wounds(id)
  }

  fn create(&mut self, entity: &str) -> ObjectId {
    self
      .objects
      .create(
        ObjectRecord {
          entity: EntityName::new(entity),
          name: String::from(entity),
          position: Default::default(),
          direction: Default::default(),
          game_vertex: Some(GraphVertexId::of_index(0)),
          placement: None,
          story_id: None,
          switching: ObjectSwitching::ByDistance,
          is_level_scoped: false,
        },
        Some(LevelId::new(0, "shore")),
      )
      .expect("created")
  }

  pub(crate) fn add_stalker(&mut self, rank: i32) -> ObjectId {
    let id: ObjectId = self.add("stalker");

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

  pub(crate) fn set_visual(&mut self, id: ObjectId, visual: &str) {
    self
      .objects
      .set_visual(id, ObjectVisual::of_name(visual).expect("a visual"));
  }

  pub(crate) fn get_health(&self, id: ObjectId) -> f32 {
    self.objects.get_creatures().get(id).expect("a creature").health
  }

  pub(crate) fn set_health(&mut self, id: ObjectId, health: f32) {
    self.objects.set_creature(id, ObjectCreature { health });
  }

  pub(crate) fn set_time_factor(&mut self, factor: f32) {
    self.time_factor = factor;
  }

  pub(crate) fn set_hit_power(&mut self, power: f32) {
    self
      .hooks
      .after_hit_calcs
      .replace(Arc::new(move |_: &ObjectRegistry, _: &Hit, _: f32| -> f32 { power }) as Arc<HealthHitModifier>);
  }

  pub(crate) fn raise_hit_power(&mut self, amount: f32) {
    self
      .hooks
      .after_hit_calcs
      .replace(
        Arc::new(move |_: &ObjectRegistry, _: &Hit, power: f32| -> f32 { power + amount }) as Arc<HealthHitModifier>,
      );
  }

  pub(crate) fn get_attribute(&self, id: ObjectId, attribute: AttributeId) -> f32 {
    AttributeValues::new(&self.registry, self.attributes.get(id)).get_value(attribute)
  }

  /// Returns the tick of the last change to the attributes of creature `id`.
  pub(crate) fn get_attributes_tick(&self, id: ObjectId) -> Option<u64> {
    self.attributes.get_changed_tick(id)
  }

  /// Returns whether creature `id` has a row of attributes.
  pub(crate) fn has_attributes(&self, id: ObjectId) -> bool {
    self.attributes.contains(id)
  }

  pub(crate) fn set_attribute(&mut self, id: ObjectId, attribute: AttributeId, value: f32) {
    self.change_attributes(id, |row, registry| {
      row.set_base(attribute, value, registry);
    });
  }

  /// Adds `magnitude` to `attribute` of creature `id` as an item it wears does.
  pub(crate) fn wear_modifier(&mut self, id: ObjectId, attribute: AttributeId, magnitude: f32) {
    self.modifiers.modifiers.push((
      id,
      AttributeModifier {
        attribute,
        operation: ModifierOperation::Add,
        magnitude,
      },
    ));
  }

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

  pub(crate) fn change(&mut self, creature: ObjectId, attribute: AttributeId, amount: f32) {
    self.changes.push(CreatureAttributeChange {
      creature,
      attribute,
      amount,
    });
  }

  pub(crate) fn step(&mut self, hits: &[Hit]) -> Vec<CreatureDamage> {
    let mut damages: Vec<CreatureDamage> = Vec::new();

    Health::step(
      &self.time,
      HealthContext {
        configs: &self.configs,
        overrides: self.overrides,
        stores: &mut self.stores,
        sources: AttributeSources::new(&self.registry, &[&self.modifiers]),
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

  /// Ends the condition of creatures that left since the last call.
  pub(crate) fn forget(&mut self) {
    let lifecycle: ObjectLifecycle = self.objects.take_lifecycle();

    self.stores.forget(&lifecycle);
  }

  pub(crate) fn wait(&mut self, count: u64) {
    for _ in 0..count {
      self.step(&[]);
    }
  }
}

pub(crate) fn bullet(target: ObjectId, bone: Option<&str>, power: f32, armor_piercing: f32) -> Hit {
  Hit {
    target,
    owner: target,
    weapon: None,
    bone: bone.map(String::from),
    damage_type: find_damage_type("bullet"),
    power,
    armor_piercing,
    direction: Vec3::ZERO,
    impulse: 0.0,
  }
}
