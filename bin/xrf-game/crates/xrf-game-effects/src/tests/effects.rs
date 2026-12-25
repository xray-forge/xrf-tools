use std::time::Duration;

use xrf_game_attributes::{AttributeId, CreatureAttributeChange};
use xrf_game_objects::ObjectId;

use crate::system::effect_event::EffectEvent;
use crate::tests::fixtures::Scene;

/// The player.
const PLAYER: ObjectId = ObjectId::of_raw(0).expect("id 0");

/// Asserts `actual` is `expected` within a float's rounding.
fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-6, "{actual} is not {expected}");
}

#[test]
fn makes_stored_changes_in_the_row_and_leaves_owned_ones_to_their_systems() {
  let mut scene: Scene = Scene::default();
  let owned: Vec<CreatureAttributeChange> = scene.put_on(PLAYER, &["medkit_script"], 0);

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

  scene.put_on(PLAYER, &["vodka"], 0);

  assert_near(scene.values(PLAYER).get_value(AttributeId::SATIETY), 0.8);
  assert_near(scene.values(PLAYER).get_value(AttributeId::ALCOHOL), 0.1);
}

#[test]
fn raises_a_rate_while_a_booster_lasts_in_real_seconds_then_takes_it_off() {
  let mut scene: Scene = Scene::default();

  scene.put_on(PLAYER, &["medkit_health", "medkit_bleeding"], 0);

  assert_near(
    scene.values(PLAYER).get_current(AttributeId::HEALTH_RESTORE, 0.0001),
    0.0101,
  );
  assert_near(
    scene.values(PLAYER).get_current(AttributeId::WOUNDS_HEALING, 0.0),
    0.005,
  );

  scene.step(1, Duration::from_millis(9_990));

  assert_near(
    scene.values(PLAYER).get_current(AttributeId::HEALTH_RESTORE, 0.0001),
    0.0101,
  );

  scene.step(2, Duration::from_millis(10));

  assert_near(
    scene.values(PLAYER).get_current(AttributeId::HEALTH_RESTORE, 0.0001),
    0.0001,
  );
  assert!(scene.active.is_empty());
  assert!(scene.events.contains(&EffectEvent::Expired {
    target: PLAYER,
    effect: scene.definitions.find("medkit_health").expect("the medkit's booster"),
  }));
}

#[test]
fn replaces_a_booster_of_one_kind_whatever_item_put_it_on() {
  let mut scene: Scene = Scene::default();

  scene.put_on(PLAYER, &["medkit_health", "medkit_bleeding"], 0);
  scene.put_on(PLAYER, &["bread", "bread_health"], 1);

  // Bread's health booster replaced the medkit's; the medkit's bleeding booster stays.
  assert_near(
    scene.values(PLAYER).get_current(AttributeId::HEALTH_RESTORE, 0.0),
    0.002,
  );
  assert_near(
    scene.values(PLAYER).get_current(AttributeId::WOUNDS_HEALING, 0.0),
    0.005,
  );
  assert_eq!(scene.active.get(PLAYER).map(|row| row.effects.len()), Some(2));
  assert!(scene.events.contains(&EffectEvent::Replaced {
    target: PLAYER,
    effect: scene.definitions.find("medkit_health").expect("the medkit's booster"),
  }));
}

#[test]
fn starts_a_booster_of_the_same_item_over_rather_than_adding_to_it() {
  let mut scene: Scene = Scene::default();

  scene.put_on(PLAYER, &["drug_booster"], 0);
  scene.step(1, Duration::from_secs(200));
  scene.put_on(PLAYER, &["drug_booster"], 2);

  assert_near(scene.values(PLAYER).get_current(AttributeId::CARRY_WEIGHT, 0.0), 20.0);
  assert_eq!(
    scene.active.get(PLAYER).and_then(|row| row.effects[0].remaining),
    Some(Duration::from_secs(300))
  );
}

#[test]
fn stacks_extends_or_refreshes_by_an_effects_own_policy() {
  let mut scene: Scene = Scene::default();
  for tick in 0..3 {
    scene.put_on(PLAYER, &["stacking"], tick);
  }

  scene.put_on(PLAYER, &["extending"], 3);
  scene.put_on(PLAYER, &["extending"], 4);

  let row = scene.active.get(PLAYER).expect("the player's effects");

  assert_eq!(row.effects[0].stacks, 2);
  assert_eq!(row.effects[1].remaining, Some(Duration::from_secs(20)));
  assert_near(scene.values(PLAYER).get_current(AttributeId::CARRY_WEIGHT, 0.0), 15.0);
}
