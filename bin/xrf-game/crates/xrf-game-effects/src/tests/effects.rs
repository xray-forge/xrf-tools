use xrf_game_attributes::{AttributeId, CreatureAttributeChange};
use xrf_game_objects::{
  EntityName, ObjectCreature, ObjectId, ObjectLifecycle, ObjectRecord, ObjectRegistry, ObjectSwitching,
};

use crate::active::active_effect::ActiveEffect;
use crate::active::effect_end::EffectEnd;
use crate::system::effect_event::EffectEvent;
use crate::system::effect_event_kind::EffectEventKind;
use crate::system::effect_query::EffectQuery;
use crate::system::effects::Effects;
use crate::tests::fixtures::Scene;

const PLAYER: ObjectId = ObjectId::of_raw(0).expect("id 0");

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-6, "{actual} is not {expected}");
}

#[test]
fn makes_stored_changes_in_the_row_and_leaves_owned_ones_to_their_systems() {
  let mut scene: Scene = Scene::default();
  let owned: Vec<CreatureAttributeChange> = scene.put_on(PLAYER, &["medkit_script"]);

  assert_eq!(
    owned,
    [
      CreatureAttributeChange {
        creature: PLAYER,
        attribute: AttributeId::HEALTH,
        amount: 0.5,
      },
      CreatureAttributeChange {
        creature: PLAYER,
        attribute: AttributeId::WOUNDS,
        amount: 0.1,
      },
    ]
  );
  assert!(scene.active.is_empty());

  scene.put_on(PLAYER, &["vodka"]);

  assert_near(scene.values(PLAYER).get_value(AttributeId::SATIETY), 0.8);
  assert_near(scene.values(PLAYER).get_value(AttributeId::ALCOHOL), 0.1);
}

#[test]
fn raises_a_rate_until_a_boosters_end_and_writes_nothing_before_it() {
  let mut scene: Scene = Scene::default();
  let restore = |scene: &Scene| scene.values(PLAYER).get_current(AttributeId::HEALTH_RESTORE, 0.0001);

  scene.time.simulation.tick = 7;
  scene.put_on(PLAYER, &["medkit_health", "medkit_bleeding"]);

  assert_near(restore(&scene), 0.0101);
  assert_near(
    scene.values(PLAYER).get_current(AttributeId::WOUNDS_HEALING, 0.0),
    0.005,
  );

  scene.step(1_006);

  assert_near(restore(&scene), 0.0101);
  assert_eq!(scene.active.get_changed_tick(PLAYER), Some(7));

  scene.step(1_007);

  assert_near(restore(&scene), 0.0001);
  assert!(scene.active.is_empty());
  assert!(scene.events.contains(&EffectEvent {
    kind: EffectEventKind::Expired,
    target: PLAYER,
    effect: scene.find("medkit_health"),
    source: Scene::source(1),
  }));
}

#[test]
fn ends_an_effect_of_the_game_clock_by_game_time_alone() {
  let mut scene: Scene = Scene::default();

  scene.time.game = 5_000;
  scene.put_on(PLAYER, &["hunger"]);
  scene.time.game = 64_999;
  scene.step(1_000_000);

  assert_eq!(scene.list(PLAYER), ["hunger"]);

  scene.time.game = 65_000;
  scene.step(1_000_001);

  assert!(scene.active.is_empty());
}

#[test]
fn replaces_a_booster_of_one_kind_whatever_item_put_it_on() {
  let mut scene: Scene = Scene::default();

  scene.put_on(PLAYER, &["medkit_health", "medkit_bleeding"]);
  scene.put_on_from(PLAYER, &["bread", "bread_health"], &Scene::source(2));

  // Bread's health booster replaced the medkit's, and the medkit's bleeding booster stays.
  assert_near(
    scene.values(PLAYER).get_current(AttributeId::HEALTH_RESTORE, 0.0),
    0.002,
  );
  assert_near(
    scene.values(PLAYER).get_current(AttributeId::WOUNDS_HEALING, 0.0),
    0.005,
  );
  assert_eq!(scene.list(PLAYER), ["bread_health", "medkit_bleeding"]);
  assert!(scene.events.contains(&EffectEvent {
    kind: EffectEventKind::Replaced,
    target: PLAYER,
    effect: scene.find("medkit_health"),
    source: Scene::source(1),
  }));
}

#[test]
fn starts_a_booster_of_the_same_item_over_rather_than_adding_to_it() {
  let mut scene: Scene = Scene::default();

  scene.put_on(PLAYER, &["drug_booster"]);
  scene.step(20_000);
  scene.put_on_from(PLAYER, &["drug_booster"], &Scene::source(2));

  assert_near(scene.values(PLAYER).get_current(AttributeId::CARRY_WEIGHT, 0.0), 20.0);
  assert_eq!(
    scene.active.get(PLAYER).map(|row| row.effects.clone()),
    Some(vec![ActiveEffect {
      effect: scene.find("drug_booster"),
      source: Scene::source(2),
      applied: 20_000,
      end: Some(EffectEnd::Simulation(50_000)),
      stacks: 1,
    }])
  );
}

#[test]
fn stacks_extends_or_refreshes_by_an_effects_own_policy() {
  let mut scene: Scene = Scene::default();

  for tick in 0..3 {
    scene.time.simulation.tick = tick;
    scene.put_on(PLAYER, &["stacking"]);
  }

  scene.put_on(PLAYER, &["extending"]);
  scene.put_on(PLAYER, &["extending"]);

  let row = scene.active.get(PLAYER).expect("the player's effects");

  assert_eq!((row.effects[0].stacks, row.effects[0].applied), (2, 0));
  assert_eq!(row.effects[0].end, Some(EffectEnd::Simulation(1_002)));
  assert_eq!(row.effects[1].end, Some(EffectEnd::Simulation(2_002)));
  assert_near(scene.values(PLAYER).get_current(AttributeId::CARRY_WEIGHT, 0.0), 15.0);
}

#[test]
fn removes_the_effects_of_one_source_or_group_and_leaves_the_others() {
  let mut scene: Scene = Scene::default();

  scene.put_on(PLAYER, &["medkit_health", "medkit_bleeding"]);
  scene.put_on_from(PLAYER, &["drug_booster", "hidden"], &Scene::source(2));
  scene.time.simulation.tick = 5;

  Effects::remove(PLAYER, EffectQuery::Source(&Scene::source(3)), scene.context());
  Effects::remove(PLAYER, EffectQuery::Group("nothing"), scene.context());

  assert_eq!(
    scene.active.get_changed_tick(PLAYER),
    Some(0),
    "nothing chosen, nothing written"
  );

  Effects::remove(PLAYER, EffectQuery::Group("visibility"), scene.context());

  assert_eq!(scene.list(PLAYER), ["medkit_health", "medkit_bleeding", "drug_booster"]);

  Effects::remove(PLAYER, EffectQuery::Source(&Scene::source(1)), scene.context());

  assert_eq!(scene.list(PLAYER), ["drug_booster"]);
  assert_near(scene.values(PLAYER).get_current(AttributeId::HEALTH_RESTORE, 0.0), 0.0);
  assert_near(scene.values(PLAYER).get_current(AttributeId::CARRY_WEIGHT, 0.0), 20.0);

  Effects::remove(PLAYER, EffectQuery::All, scene.context());

  assert!(scene.active.is_empty());
  assert_eq!(
    scene.list_told(EffectEventKind::Removed),
    ["hidden", "medkit_health", "medkit_bleeding", "drug_booster"]
  );
}

#[test]
fn removes_the_effects_of_the_dead_and_the_offline_and_keeps_those_of_the_living() {
  let mut scene: Scene = Scene::default();
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut create = || {
    let record: ObjectRecord = ObjectRecord {
      entity: EntityName::new("creature"),
      name: String::from("creature"),
      position: Default::default(),
      direction: Default::default(),
      game_vertex: None,
      placement: None,
      story_id: None,
      switching: ObjectSwitching::ByDistance,
      is_level_scoped: false,
    };
    let id: ObjectId = objects.create(record, None).expect("a creature");

    objects.set_creature(id, ObjectCreature { health: 1.0 });
    objects.bring_online(id, 0);

    id
  };
  let [dead, offline, living]: [ObjectId; 3] = [create(), create(), create()];

  objects.take_lifecycle();

  for id in [dead, offline, living] {
    scene.put_on(id, &["drug_booster"]);
  }

  objects.set_creature(dead, ObjectCreature { health: 0.0 });
  objects.take_offline(offline);

  let lifecycle: ObjectLifecycle = objects.take_lifecycle();

  Effects::forget(&objects, &lifecycle, scene.context());

  assert_eq!(
    scene.active.iter().map(|(id, _)| id).collect::<Vec<ObjectId>>(),
    [living]
  );
  assert_eq!(
    scene.list_told(EffectEventKind::Removed),
    ["drug_booster", "drug_booster"]
  );
  assert_near(scene.values(dead).get_current(AttributeId::CARRY_WEIGHT, 0.0), 0.0);
}
