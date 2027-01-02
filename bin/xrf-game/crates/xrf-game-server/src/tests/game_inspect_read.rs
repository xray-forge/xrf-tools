use std::sync::Arc;
use std::time::Duration;

use xrf_game_animation::{CreatureCycle, CreatureKind, CreatureMotion};
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{
  EntityName, ObjectAmmo, ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSchedule, ObjectScheduleKind,
  ObjectSwitching, ObjectTrader, PlacementKey, StoryId,
};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::fixtures::fixture_states::{LEVEL, player_id, record, state, static_data_mut};
use xrf_math::glam::Vec3;

use crate::read::game_object_reference::GameObjectReference;
use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_motion::GameInspectMotion;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_report::GameInspectReport;

struct Added {
  smart: ObjectId,
  squad: ObjectId,
  member: ObjectId,
  item: ObjectId,
}

fn field() -> (LoopStepper<GameState>, Added) {
  let (field, added) = create_field();
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), field);

  stepper.step([]).expect("a step");

  (stepper, added)
}

fn create_field() -> (GameState, Added) {
  let mut field: GameState = state();
  let objects: &mut ObjectRegistry = &mut field.world.objects;
  let mut create = |record: ObjectRecord| objects.create(record, Some(*LEVEL)).expect("a free slot");
  let smart: ObjectId = create(record(
    String::from("zat_smart"),
    "stalker",
    Vec3::new(5_000.0, 0.0, 0.0),
  ));
  let squad: ObjectId = create(ObjectRecord {
    switching: ObjectSwitching::Group,
    ..record(String::from("zat_squad"), "stalker", Vec3::new(4_000.0, 0.0, 0.0))
  });
  let member: ObjectId = create(record(String::from("zat_member"), "stalker", Vec3::new(30.0, 0.0, 0.0)));
  let item: ObjectId = create(ObjectRecord {
    entity: EntityName::new("ammo_9x18_fmj"),
    ..record(String::from("zat_ammo"), "ammo_test", Vec3::new(30.0, 0.0, 0.0))
  });

  assert!(objects.join_group(squad, member));
  assert!(objects.form_group(squad, Some(smart)));
  assert!(objects.transfer(item, Some(member), 0));
  assert!(objects.set_creature(member, ObjectCreature { health: 0.75 }));
  assert!(objects.set_schedule(
    member,
    ObjectSchedule {
      kind: ObjectScheduleKind::Creature,
      direct_control: true,
      updated: None,
    }
  ));
  assert!(objects.set_ammo(item, ObjectAmmo { rounds: 30 }));
  assert!(objects.set_trader(
    member,
    ObjectTrader {
      profile: String::from("zat_stalker_profile"),
      character: Some(String::from("zat_stalker_character")),
      rank: Some(250),
      reputation: None,
      is_infinite_ammo: false,
    }
  ));

  (
    field,
    Added {
      smart,
      squad,
      member,
      item,
    },
  )
}

fn read(stepper: &LoopStepper<GameState>, target: GameObjectReference) -> GameInspectReport {
  GameInspectRead { target }.read(stepper)
}

#[test]
fn reads_one_object_with_its_relations_schedule_and_concern_tables() {
  let (stepper, added) = field();
  let report: GameInspectReport = read(&stepper, GameObjectReference::Id(added.member));
  let member: GameInspectObject = report.object.expect("the member stands");

  assert_eq!(member.id, added.member);
  assert_eq!(member.name, "zat_member");
  assert_eq!(member.level.as_deref(), Some("shore"));
  assert_eq!(member.online_since_tick, Some(0), "online since the first update");
  assert_eq!(member.squad.as_ref().map(|squad| squad.id), Some(added.squad));
  assert_eq!(
    member.smart.as_ref().map(|smart| smart.name.as_str()),
    Some("zat_smart")
  );
  assert_eq!(member.children.count, 1);
  assert_eq!(member.children.listed[0].id, added.item);
  assert_eq!(member.health, Some(0.75));
  assert_eq!(
    member.describe_schedule(),
    ["a creature, under A-Life's direct control", "not updated offline yet"],
    "online, so not updated offline"
  );
  assert_eq!(
    member.describe_summary(),
    format!("{} zat_member: stalker", added.member)
  );
  assert_eq!(
    member.describe_relations(),
    [
      String::from("held by nothing"),
      String::from("holds 1:"),
      format!("  {} zat_ammo, online", added.item),
      format!("member of squad {} zat_squad, online", added.squad),
      format!("assigned to smart terrain {} zat_smart", added.smart),
    ]
  );
  assert_eq!(
    member.describe_concerns(),
    [
      "health 0.75",
      "profile zat_stalker_profile, character zat_stalker_character",
      "rank 250, reputation none",
      "carries 0.0 of 35.0 kg, empty hands, 0 money"
    ]
  );
  assert_eq!(member.describe_health(), ["no creature: hits dropped"]);

  let walking: GameInspectObject = GameInspectObject {
    motion: Some(GameInspectMotion::of(&CreatureMotion::begin(
      CreatureKind::Stalker,
      CreatureCycle::Walk,
      12,
      1.0,
    ))),
    ..member.clone()
  };
  let dead: GameInspectObject = GameInspectObject {
    motion: Some(GameInspectMotion::of(&CreatureMotion::begin(
      CreatureKind::Stalker,
      CreatureCycle::Death(Arc::from("norm_death_0")),
      40,
      1.0,
    ))),
    ..member
  };

  assert_eq!(walking.describe_concerns()[1], "walk ×1.00 since tick 12");
  assert_eq!(dead.describe_concerns()[1], "death norm_death_0 since tick 40");

  let item: GameInspectObject = read(&stepper, GameObjectReference::Id(added.item))
    .object
    .expect("the ammo box stands");

  assert_eq!(item.parent.as_ref().map(|parent| parent.id), Some(added.member));
  assert_eq!(item.describe_concerns(), ["30 rounds left"]);
  assert!(item.describe_health().is_empty());
  assert_eq!(
    item.describe_schedule(),
    ["A-Life never updates it offline: it has no schedule row"]
  );

  let rifle: GameInspectObject = GameInspectObject {
    rounds: None,
    magazine_rounds: Some(30),
    ammo_type: Some(1),
    secondary_magazine_rounds: Some(1),
    secondary_ammo_type: Some(0),
    ..item
  };

  assert_eq!(
    rifle.describe_concerns(),
    [
      "30 rounds loaded of ammo type 1",
      "1 rounds loaded for its second attack, of ammo type 0"
    ]
  );

  let squad: GameInspectObject = read(&stepper, GameObjectReference::Id(added.squad))
    .object
    .expect("the squad stands");

  assert_eq!(squad.members.as_ref().map(|members| members.count), Some(1));
  assert!(
    squad
      .describe_relations()
      .contains(&format!("assigned to smart terrain {} zat_smart", added.smart))
  );
}

#[test]
fn resolves_a_slot_to_the_object_standing_in_it_now_and_finds_none_by_an_id_let_go() {
  let (mut state, added) = create_field();

  // A new object takes the released slot, one generation later.
  assert!(state.release(added.item));

  let created: ObjectId = state
    .world
    .objects
    .create(record(String::from("zat_new"), "stalker", Vec3::ZERO), Some(*LEVEL))
    .expect("a free slot");

  assert_eq!(created.get_index(), added.item.get_index());
  assert_ne!(created, added.item);

  let stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);
  let slot: GameInspectReport = read(&stepper, GameObjectReference::Slot(added.item.get_index()));

  assert_eq!(slot.object.as_ref().map(|object| object.id), Some(created));
  assert!(slot.is_of(created));

  let gone: GameInspectReport = read(&stepper, GameObjectReference::Id(added.item));

  assert_eq!(gone.object, None);
  assert_eq!(
    GameInspectRead::describe(gone),
    ConsoleAnswer::fail(format!(
      "No object {}: the registry holds none by that id, or let it go",
      added.item
    ))
  );
  assert_eq!(read(&stepper, GameObjectReference::Slot(70_000)).object, None);
}

#[test]
fn finds_an_object_by_its_placement_key_before_a_story_id_of_the_same_text() {
  let (mut state, _) = create_field();
  let mut add = |name: &str, story_id: &str| {
    state
      .world
      .objects
      .create(
        ObjectRecord {
          placement: Some(PlacementKey::new(None, name).expect("a key")),
          story_id: Some(StoryId::new(story_id)),
          ..record(String::from(name), "stalker", Vec3::ZERO)
        },
        Some(*LEVEL),
      )
      .expect("a free slot")
  };
  let door: ObjectId = add("door", "zat_door");
  let other: ObjectId = add("gate", "door");
  let stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);
  let find = |text: &str| {
    read(&stepper, GameObjectReference::parse(text).expect("a reference"))
      .object
      .map(|object| object.id)
  };

  assert_eq!(find("door"), Some(door), "the key wins over the other's story id");
  assert_eq!(find("zat_door"), Some(door));
  assert_eq!(find("gate"), Some(other));
  assert_eq!(find(&other.to_string()), Some(other));
  assert_eq!(find("zat_gate"), None);
  assert!(GameObjectReference::parse(&u64::MAX.to_string()).is_err());
}

#[test]
fn shows_the_faction_of_an_object_and_how_it_and_the_player_regard_each_other() {
  let (mut game, added) = create_field();

  static_data_mut(&mut game).relations = read_definitions(
    "[relation_scale.faction]\nlevels.enemy.attitude = hostile\nlevels.friend = { from = 1, attitude = friendly }\n\
     [faction.dolg]\nregards.loner = 5\n[faction.loner]\n",
  )
  .relations;

  for (id, name) in [(added.member, "dolg"), (player_id(), "loner")] {
    let faction = game.static_data.relations.factions.find(name).expect("a faction");

    game.world.stores.factions.insert(id, faction, 0);
  }

  let stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
  let describe = |id: ObjectId| -> Vec<String> {
    read(&stepper, GameObjectReference::Id(id))
      .object
      .expect("the object stands")
      .describe_relations()
  };

  assert!(describe(added.member).ends_with(&[
    String::from("faction dolg, species none"),
    String::from("regards the player: 5 friend (friendly), by [faction.dolg] regards.loner"),
    String::from("the player regards it: 0 enemy (hostile), as no field decides"),
  ]));
  assert_eq!(
    describe(player_id()).last().map(String::as_str),
    Some("faction loner, species none"),
    "nobody is told to regard itself"
  );
}
