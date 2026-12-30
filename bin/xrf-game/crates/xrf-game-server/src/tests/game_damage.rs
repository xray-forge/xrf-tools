//! Hits of a running game in the history of damage, and what the readings make of each stage.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_attributes::{AttributeId, AttributeModifier, AttributeRegistry, ModifierOperation};
use xrf_game_health::{HitItemModifier, HitStage, HitStep};
use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_state::fixtures::combat_fixtures::{add_shooter, arm, armed_state};
use xrf_game_state::fixtures::fixture_states::{player_id, world_command};
use xrf_game_state::{GameAttackCommand, GameState, GameWorldCommand};

use crate::fixtures::fixture_game_server::create_played_server_with;
use crate::fixtures::fixture_saves::save_context;
use crate::flow::game_server::GameServer;
use crate::read::damage::game_damage_row::GameDamageRow;
use crate::read::damage::game_harm_reading::GameHarmReading;
use crate::read::damage::game_hit_step_reading::GameHitStepReading;
use crate::read::events::game_damage_history::GameDamageHistory;
use crate::read::events::game_damage_taken::GameDamageTaken;

const WAIT: Duration = Duration::from_secs(10);

#[test]
fn keeps_the_hits_that_a_running_game_lands_with_the_wound_that_opened() {
  let mut shooter: Option<ObjectId> = None;
  let mut server: GameServer<()> = create_played_server_with("damage-history", &[], |session| {
    let mut game: GameState = armed_state();
    let stalker: ObjectId = add_shooter(&mut game);

    arm(&mut game, (stalker, 30));
    game.level.name.clone_from(&session.level);
    session.save_context = Arc::new(save_context(&game.static_data));
    session.state = game;
    shooter = Some(stalker);
  });
  let shooter: u64 = shooter.expect("a shooter").get_raw();
  let deadline: Instant = Instant::now() + WAIT;

  server
    .get_simulation()
    .expect("a game runs")
    .send(world_command(GameWorldCommand::Attack(GameAttackCommand {
      attacker: shooter,
      target: Some(player_id().get_raw()),
    })))
    .expect("the loop takes commands");

  let hit: GameDamageTaken = loop {
    let history: &GameDamageHistory = &server.get_simulation().expect("a game runs").get_histories().damage;

    if let Some(told) = history.iter_newest().last() {
      break told.event.clone();
    }

    assert!(Instant::now() < deadline, "the history never told the hit");
    server.wait(WAIT);
    server.pump().expect("the game runs on");
  };

  assert_eq!((hit.object_id, hit.attacker_id), (player_id().get_raw(), shooter));
  assert!(hit.weapon_id.is_some(), "the rifle: {hit:?}");
  assert_eq!(
    (hit.damage_type.as_str(), hit.target_state),
    ("bullet", GameDamageTaken::ALIVE)
  );
  // The bullet loses a little of its 0.6 on the way, and nothing protects the player.
  assert!((0.59..0.6).contains(&hit.power), "{hit:?}");
  assert_eq!((hit.harm.power_left, hit.harm.health_lost), (hit.power, hit.power));
  // The wound is weighed at the power, and opens at a size drawn around it.
  assert!(
    (0.29..=0.9).contains(&hit.harm.wound) && hit.harm.wound != hit.power,
    "{hit:?}"
  );
}

#[test]
fn names_every_stage_of_a_hit_with_what_took_part_in_it() {
  let registry: AttributeRegistry = AttributeRegistry::default();
  let item: ObjectId = ObjectId::of_index(12);
  let items = || {
    vec![HitItemModifier {
      item,
      entity: EntityName::new("charm"),
      modifier: AttributeModifier {
        attribute: AttributeId::CARRY_WEIGHT,
        operation: ModifierOperation::Add,
        magnitude: 0.25,
      },
    }]
  };

  for (stage, name, line) in [
    (HitStage::Rank, "rank", "rank 0.500"),
    (HitStage::VisualArmor, "visual_armor", "visual armor 0.500"),
    (HitStage::Hide, "hide", "hide 0.500"),
    (
      HitStage::WornArmor {
        item,
        entity: EntityName::new("vest"),
      },
      "worn_armor",
      "vest 12 0.500",
    ),
    (
      HitStage::Protection { items: items() },
      "protection",
      "protection (charm 12 carry_weight +0.25) 0.500",
    ),
    (
      HitStage::Immunity { items: items() },
      "immunity",
      "immunity (charm 12 carry_weight +0.25) 0.500",
    ),
    (HitStage::DamageTaken, "damage_taken", "damage taken 0.500"),
    (HitStage::Script, "script", "script 0.500"),
  ] {
    let reading: GameHitStepReading = GameHitStepReading::of(&HitStep { stage, power: 0.5 }, &registry);

    assert_eq!((reading.stage, reading.describe().as_str()), (name, line));
  }
}

#[test]
fn names_a_damage_type_with_the_one_it_derives_from() {
  let row = |derives_from: Option<&str>| GameDamageRow {
    damage_type: String::from("frost"),
    derives_from: derives_from.map(String::from),
    harm: GameHarmReading {
      steps: Vec::new(),
      power_left: 0.5,
      health_lost: 0.5,
      stamina_lost: 0.0,
      added: None,
      wound: 0.0,
    },
    hits_to_kill: Some(2),
  };

  assert!(row(Some("burn")).describe(14).starts_with("frost (burn)  "));
  assert!(row(None).describe(14).starts_with("frost         "));
}

#[test]
fn counts_the_hits_that_kill_and_none_for_the_dead_or_for_a_hit_without_harm() {
  for (health, lost, hits) in [
    (1.0, 0.25, Some(4)),
    (1.0, 0.3, Some(4)),
    (0.5, 2.0, Some(1)),
    (1.0, 0.0, None),
    (0.0, 0.5, None),
  ] {
    assert_eq!(GameDamageRow::count_hits(health, lost), hits, "{lost} of {health}");
  }
}
