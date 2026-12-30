use std::time::Duration;

use xrf_game_attributes::{
  AttributeAggregate, AttributeId, AttributeModifier, AttributeRegistry, AttributeSource, AttributeSources,
  AttributeValues, CreatureAttributes, ModifierOperation, SourcedModifier,
};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::{StaminaActivity, StaminaExertion};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::metabolism::metabolism_config::MetabolismConfig;
use crate::stamina::stamina::Stamina;
use crate::stamina::stamina_config::StaminaConfig;
use crate::system::vitals::Vitals;
use crate::system::vitals_context::VitalsContext;

const ACTOR: ObjectId = ObjectId::of_raw(1).expect("id 1");

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-5, "{actual} is not {expected}");
}

/// Worn items that give every creature their modifiers.
#[derive(Default)]
struct Gear(Vec<AttributeModifier>);

impl AttributeSource for Gear {
  fn visit_modifiers(&self, _: &ObjectRegistry, creature: ObjectId, visit: &mut dyn FnMut(SourcedModifier)) {
    for modifier in &self.0 {
      visit(SourcedModifier {
        source: creature,
        modifier: *modifier,
      });
    }
  }
}

struct Body {
  config: StaminaConfig,
  metabolism: MetabolismConfig,
  registry: AttributeRegistry,
  gear: Gear,
  attributes: Store<CreatureAttributes, Online>,
  stamina: Store<Stamina, Online>,
  tick: u64,
}

impl Body {
  fn new() -> Self {
    let mut stamina: Store<Stamina, Online> = Store::default();

    stamina.insert(ACTOR, Stamina::default(), 0);

    Self {
      config: StaminaConfig {
        stand_power: 0.0,
        satiety_restore: 0.01,
        ..StaminaConfig::default()
      },
      metabolism: MetabolismConfig {
        satiety_rate: 0.001,
        alcohol_rate: -0.01,
      },
      registry: AttributeRegistry::default(),
      gear: Gear::default(),
      attributes: Store::default(),
      stamina,
      tick: 0,
    }
  }

  fn stand(&mut self, game_seconds: f32) {
    self.tick += 1;
    Vitals::step(VitalsContext {
      config: &self.config,
      metabolism: &self.metabolism,
      sources: AttributeSources::new(&self.registry, &[&self.gear]),
      objects: &ObjectRegistry::default(),
      attributes: &mut self.attributes,
      stamina: &mut self.stamina,
      exertions: &[StaminaExertion {
        activity: StaminaActivity::Standing,
        game_seconds,
        ..StaminaExertion::of_creature(ACTOR)
      }],
      losses: &[],
      changes: &[],
      game_step: Duration::from_secs_f32(game_seconds),
      tick: self.tick,
    });
  }

  fn get(&self, attribute: AttributeId) -> f32 {
    AttributeValues::new(&self.registry, self.attributes.get(ACTOR)).get_value(attribute)
  }

  fn set(&mut self, attribute: AttributeId, value: f32) {
    let registry: &AttributeRegistry = &self.registry;

    if !self.attributes.contains(ACTOR) {
      self.attributes.insert(ACTOR, CreatureAttributes::default(), self.tick);
    }

    if let Some(mut row) = self.attributes.get_mut(ACTOR, self.tick) {
      row.set_base(attribute, value, registry);
    }
  }

  fn get_stamina(&self) -> f32 {
    self.stamina.get(ACTOR).expect("the actor's stamina").get_value()
  }

  fn set_stamina(&mut self, value: f32) {
    let config: StaminaConfig = self.config;

    if let Some(mut row) = self.stamina.get_mut(ACTOR, self.tick) {
      row.set_value(value, &config);
    }
  }
}

#[test]
fn hungers_and_sobers_over_game_time_never_past_their_range() {
  let mut body: Body = Body::new();

  body.set(AttributeId::ALCOHOL, 0.05);
  body.stand(100.0);

  assert_near(body.get(AttributeId::SATIETY), 0.9);
  assert_near(body.get(AttributeId::ALCOHOL), 0.0);

  body.stand(1000.0);

  assert_near(body.get(AttributeId::SATIETY), 0.0);
  assert_near(body.get(AttributeId::ALCOHOL), 0.0);
}

#[test]
fn writes_nothing_for_a_starved_sober_body() {
  let mut body: Body = Body::new();

  body.set(AttributeId::SATIETY, 0.0);

  let changed: Option<u64> = body.attributes.get_changed_tick(ACTOR);

  body.stand(10.0);

  assert_eq!(body.attributes.get_changed_tick(ACTOR), changed);
}

#[test]
fn restores_stamina_by_satiety_after_hunger_and_by_its_boost() {
  let mut body: Body = Body::new();

  body.set_stamina(0.5);
  body.set(AttributeId::SATIETY, 0.6);
  body.stand(100.0);

  // Satiety is 0.5 after the tick's hunger, and restores 0.01 of that in a game second.
  assert_near(body.get_stamina(), 0.5 + 0.5);

  let mut boosted: Body = Body::new();
  let mut aggregate: AttributeAggregate = AttributeAggregate::new(AttributeId::POWER_RESTORE);

  aggregate.add_modifier(
    &AttributeModifier {
      attribute: AttributeId::POWER_RESTORE,
      operation: ModifierOperation::Add,
      magnitude: 0.01,
    },
    1,
  );
  boosted.set(AttributeId::SATIETY, 0.2);
  boosted
    .attributes
    .get_mut(ACTOR, 0)
    .expect("the row")
    .set_aggregates(vec![aggregate]);
  boosted.set_stamina(0.0);
  boosted.stand(10.0);

  // Satiety is 0.19, at a rate of 0.02 a game second for 10 seconds.
  assert_near(boosted.get_stamina(), 0.038);
}

#[test]
fn restores_stamina_by_what_a_body_wears() {
  let mut body: Body = Body::new();

  body.gear.0.push(AttributeModifier {
    attribute: AttributeId::POWER_RESTORE,
    operation: ModifierOperation::Add,
    magnitude: 0.01,
  });
  body.set(AttributeId::SATIETY, 0.2);
  body.set_stamina(0.0);
  body.stand(10.0);

  // Satiety is 0.19, at a rate of 0.02 a game second for 10 seconds, as with an effect of the same strength.
  assert_near(body.get_stamina(), 0.038);
}

#[test]
fn feeds_a_body_by_what_it_wears_even_a_starved_one() {
  let mut body: Body = Body::new();
  let modify = |magnitude: f32| AttributeModifier {
    attribute: AttributeId::SATIETY_RESTORE,
    operation: ModifierOperation::Add,
    magnitude,
  };

  body.gear.0.push(modify(0.003));
  body.stand(100.0);

  assert!(!body.attributes.contains(ACTOR), "a full body is not written");

  body.set(AttributeId::SATIETY, 0.0);
  body.stand(100.0);

  // Hunger takes 0.001 of the 0.003 a game second.
  assert_near(body.get(AttributeId::SATIETY), 0.2);

  body.gear.0 = vec![modify(-0.003)];
  body.set(AttributeId::SATIETY, 0.0);

  let changed: Option<u64> = body.attributes.get_changed_tick(ACTOR);

  body.stand(100.0);

  assert_eq!(body.attributes.get_changed_tick(ACTOR), changed, "nothing left to lose");
}

#[test]
fn reads_hunger_and_sobering_from_the_condition_section() {
  let file: ConfigFile = ConfigFile::parse(
    "actor.ltx",
    "[actor_condition]\nsatiety_v = 0.0000162\nalcohol_v = -0.0003\n",
  )
  .expect("the condition section");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let config: MetabolismConfig = MetabolismConfig::read(
    &mut file
      .read_section("actor_condition", &mut issues)
      .expect("[actor_condition]"),
  );

  assert!(issues.is_empty(), "{issues:?}");
  assert_near(config.satiety_rate, 0.000_016_2);
  assert_near(config.alcohol_rate, -0.0003);
}
