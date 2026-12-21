use std::sync::Arc;
use std::time::Duration;

use xrf_game_animation::{CreatureCycle, CreatureKind, CreatureMotion};
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{
  ObjectAmmo, ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSchedule, ObjectScheduleKind,
  ObjectSwitching, ObjectTrader, ObjectWeapon,
};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{LEVEL, record, state};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_report::GameInspectReport;
use crate::read::inspect::game_inspect_target::GameInspectTarget;

/// Ids of the objects `field` adds to the test field.
struct Added {
  smart: ObjectId,
  squad: ObjectId,
  member: ObjectId,
  item: ObjectId,
}

/// Creates the test field with a squad assigned to a smart terrain, its one member 30 m along `+x` a trader with health
/// holding an ammo box, stepped once so A-Life brings nearby objects online.
fn field() -> (LoopStepper<GameState>, Added) {
  let (field, added) = create_field();
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), field);

  stepper.step([]).expect("a step");

  (stepper, added)
}

/// Creates the `field` state before stepping.
fn create_field() -> (GameState, Added) {
  let mut field: GameState = state();
  let objects: &mut ObjectRegistry = &mut field.world.objects;
  let mut create = |record: ObjectRecord| objects.create(record, Some(LEVEL)).expect("a free slot");
  let smart: ObjectId = create(record(
    String::from("zat_smart"),
    ClsId::AiStlS,
    Vec3::new(5_000.0, 0.0, 0.0),
    900,
  ));
  let squad: ObjectId = create(ObjectRecord {
    switching: ObjectSwitching::Group,
    ..record(
      String::from("zat_squad"),
      ClsId::AiStlS,
      Vec3::new(4_000.0, 0.0, 0.0),
      901,
    )
  });
  let member: ObjectId = create(record(
    String::from("zat_member"),
    ClsId::AiStlS,
    Vec3::new(30.0, 0.0, 0.0),
    902,
  ));
  let item: ObjectId = create(ObjectRecord {
    section: String::from("ammo_9x18_fmj"),
    ..record(String::from("zat_ammo"), ClsId::AmmoS, Vec3::new(30.0, 0.0, 0.0), 903)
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

/// Reads `target` from the state of `stepper`.
fn read(stepper: &LoopStepper<GameState>, target: GameInspectTarget) -> GameInspectReport {
  GameInspectRead { target }.read(stepper)
}

#[test]
fn reads_one_object_with_its_relations_schedule_and_concern_tables() {
  let (stepper, added) = field();
  let report: GameInspectReport = read(&stepper, GameInspectTarget::Id(added.member));
  let member: GameInspectObject = report.object.expect("the member stands");

  assert_eq!(member.id, added.member);
  assert_eq!(member.record.name, "zat_member");
  assert_eq!(member.level, Some(LEVEL));
  assert_eq!(member.online_since, Some(0), "online since the first update");
  assert_eq!(member.squad.as_ref().map(|squad| squad.id), Some(added.squad));
  assert_eq!(
    member.smart.as_ref().map(|smart| smart.name.as_str()),
    Some("zat_smart")
  );
  assert_eq!(member.children.count, 1);
  assert_eq!(member.children.listed[0].id, added.item);
  assert_eq!(member.creature, Some(ObjectCreature { health: 0.75 }));
  assert_eq!(
    member.describe_schedule(),
    ["a creature, under A-Life's direct control", "not updated offline yet"],
    "online, so not updated offline"
  );
  assert_eq!(
    member.describe_summary(),
    format!("{} zat_member: stalker, class AI_STL_S", added.member)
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
      "carries 0.0 of 35.0 kg, empty hands"
    ]
  );
  assert_eq!(member.describe_health(), ["no creature section: hits dropped"]);

  let walking: GameInspectObject = GameInspectObject {
    motion: Some(CreatureMotion::begin(
      CreatureKind::Stalker,
      CreatureCycle::Walk,
      12,
      1.0,
    )),
    ..member.clone()
  };
  let dead: GameInspectObject = GameInspectObject {
    motion: Some(CreatureMotion::begin(
      CreatureKind::Stalker,
      CreatureCycle::Death(Arc::from("norm_death_0")),
      40,
      1.0,
    )),
    ..member
  };

  assert_eq!(walking.describe_concerns()[1], "walk ×1.00 since tick 12");
  assert_eq!(dead.describe_concerns()[1], "death norm_death_0 since tick 40");

  let item: GameInspectObject = read(&stepper, GameInspectTarget::Id(added.item))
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
    ammo: None,
    weapon: Some(ObjectWeapon {
      rounds: 30,
      ammo_type: 1,
      addon_flags: 0,
    }),
    ..item
  };

  assert_eq!(rifle.describe_concerns(), ["30 rounds loaded of ammo type 1"]);

  let squad: GameInspectObject = read(&stepper, GameInspectTarget::Id(added.squad))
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

  // The ammo box let go, its slot taken by an object created after, a generation on.
  assert!(state.release(added.item));

  let created: ObjectId = state
    .world
    .objects
    .create(
      record(
        String::from("zat_new"),
        ClsId::AiStlS,
        Vec3::ZERO,
        ObjectRecord::NO_SPAWN_ID,
      ),
      Some(LEVEL),
    )
    .expect("a free slot");

  assert_eq!(created.get_index(), added.item.get_index());
  assert_ne!(created, added.item);

  let stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);
  let slot: GameInspectReport = read(&stepper, GameInspectTarget::Slot(added.item.get_index()));

  assert_eq!(slot.object.as_ref().map(|object| object.id), Some(created));
  assert!(slot.is_of(created));

  let gone: GameInspectReport = read(&stepper, GameInspectTarget::Id(added.item));

  assert_eq!(gone.object, None);
  assert_eq!(
    GameInspectRead::describe(gone),
    ConsoleAnswer::fail(format!(
      "No object {}: the registry holds none by that id, or let it go",
      added.item
    ))
  );
  assert_eq!(read(&stepper, GameInspectTarget::Slot(70_000)).object, None);
}
