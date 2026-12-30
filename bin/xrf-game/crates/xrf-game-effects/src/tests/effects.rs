use xrf_game_attributes::{AttributeId, CreatureAttributeChange};
use xrf_game_objects::{
  EntityName, ObjectCreature, ObjectId, ObjectLifecycle, ObjectRecord, ObjectRegistry, ObjectSwitching,
};
use xrf_game_world::{Online, Store};

use crate::active::active_effect::ActiveEffect;
use crate::active::effect_end::EffectEnd;
use crate::active::effect_source::EffectSource;
use crate::request::effect_request::EffectRequest;
use crate::request::effect_requests::EffectRequests;
use crate::system::effect_event::EffectEvent;
use crate::system::effect_event_kind::EffectEventKind;
use crate::system::effect_query::EffectQuery;
use crate::system::effects::Effects;
use crate::tests::fixtures::Scene;

const PLAYER: ObjectId = ObjectId::of_raw(0).expect("id 0");

fn record() -> ObjectRecord {
  ObjectRecord {
    entity: EntityName::new("creature"),
    name: String::from("creature"),
    position: Default::default(),
    direction: Default::default(),
    game_vertex: None,
    placement: None,
    story_id: None,
    switching: ObjectSwitching::ByDistance,
    is_level_scoped: false,
  }
}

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
fn stacks_or_extends_by_an_effects_own_policy_with_the_last_source() {
  let mut scene: Scene = Scene::default();

  for tick in 0..3 {
    scene.time.simulation.tick = tick;
    scene.put_on(PLAYER, &["stacking"]);
  }

  scene.put_on(PLAYER, &["extending"]);
  scene.put_on_from(PLAYER, &["extending"], &EffectSource::Command);

  let row = scene.active.get(PLAYER).expect("the player's effects");

  assert_eq!((row.effects[0].stacks, row.effects[0].applied), (2, 2));
  assert_eq!(row.effects[0].end, Some(EffectEnd::Simulation(1_002)));
  assert_eq!(row.effects[1].end, Some(EffectEnd::Simulation(2_002)));
  assert_eq!(row.effects[1].source, EffectSource::Command);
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
fn answers_the_requests_of_the_living_in_order_once_and_drops_those_of_the_dead() {
  let mut scene: Scene = Scene::default();
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let [living, dead]: [ObjectId; 2] = [1.0, 0.0].map(|health| {
    let id: ObjectId = objects.create(record(), None).expect("an id");

    objects.set_creature(id, ObjectCreature { health });

    id
  });
  let apply = |effect: &str| EffectRequest::Apply {
    effect: scene.find(effect),
    source: EffectSource::Command,
  };
  let requests: Vec<EffectRequest> = vec![
    apply("medkit_script"),
    apply("drug_booster"),
    EffectRequest::RemoveAll,
    apply("bread_health"),
    apply("hidden"),
    EffectRequest::Remove {
      effect: scene.find("bread_health"),
    },
    // Not on.
    EffectRequest::Remove {
      effect: scene.find("stacking"),
    },
  ];
  let mut rows: Store<EffectRequests, Online> = Store::default();
  let mut changes: Vec<CreatureAttributeChange> = Vec::new();

  for id in [living, dead] {
    rows.insert(
      id,
      EffectRequests {
        requests: requests.clone(),
      },
      0,
    );
  }

  Effects::answer(&mut rows, &objects, &mut changes, scene.context());

  assert!(rows.is_empty());
  assert_eq!(scene.list(living), ["hidden"]);
  assert_eq!(
    scene.list_told(EffectEventKind::Removed),
    ["drug_booster", "bread_health"]
  );
  assert_eq!(changes.len(), 2, "health and wounds are left to their system");
  assert!(changes.iter().all(|change| change.creature == living));
  assert!(!scene.active.contains(dead));
}

#[test]
fn removes_the_effects_of_the_dead_and_the_offline_and_keeps_those_of_the_living() {
  let mut scene: Scene = Scene::default();
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut create = || {
    let id: ObjectId = objects.create(record(), None).expect("a creature");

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
