use std::time::Duration;

use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{LEVEL, record, state};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::read::alife::game_alife_lists::GameAlifeLists;
use crate::read::alife::game_alife_near_squad::GameAlifeNearSquad;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::alife::game_alife_report::GameAlifeReport;
use crate::read::game_read::GameRead;

/// Places `record` on the test level and returns its id.
fn create(objects: &mut ObjectRegistry, record: ObjectRecord) -> ObjectId {
  objects.create(record, Some(LEVEL)).expect("a free slot")
}

/// Creates the test field with stalkers every 20 m along `+z` and a squad assigned to a smart terrain, members 30 m and
/// 50 m along `+x`, its own record far off. Stepped once, so A-Life brings nearby objects online.
fn stepped_field() -> LoopStepper<GameState> {
  let mut field: GameState = state();
  let objects: &mut ObjectRegistry = &mut field.world.objects;
  let smart: ObjectId = create(
    objects,
    record(
      String::from("zat_smart"),
      ClsId::AiStlS,
      Vec3::new(5_000.0, 0.0, 0.0),
      900,
    ),
  );
  let squad: ObjectId = create(
    objects,
    ObjectRecord {
      switching: ObjectSwitching::Group,
      ..record(
        String::from("zat_squad"),
        ClsId::AiStlS,
        Vec3::new(4_000.0, 0.0, 0.0),
        901,
      )
    },
  );

  for (name, x, spawn_id) in [("zat_member_a", 30.0, 902), ("zat_member_b", 50.0, 903)] {
    let member: ObjectId = create(
      objects,
      record(String::from(name), ClsId::AiStlS, Vec3::new(x, 0.0, 0.0), spawn_id),
    );

    assert!(objects.join_group(squad, member));
  }

  assert!(objects.form_group(squad, Some(smart)));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), field);

  stepper.step([]).expect("a step");
  stepper
}

#[test]
fn reads_the_online_objects_nearest_the_player_the_nearest_first_the_player_left_out() {
  let stepper: LoopStepper<GameState> = stepped_field();
  let report: GameAlifeReport = GameAlifeRead { rows: 4 }.read(&stepper);
  let lists: GameAlifeLists = report.lists.clone().expect("the player stands somewhere");
  let names: Vec<&str> = lists.objects.iter().map(|object| object.name.as_str()).collect();
  let distances: Vec<f32> = lists.objects.iter().map(|object| object.distance).collect();

  assert_eq!(names, ["stalker_0", "stalker_1", "zat_member_a", "stalker_2"]);
  assert_eq!(distances, [0.0, 20.0, 30.0, 40.0]);
  assert!(
    lists.objects.iter().all(|object| object.since == 0),
    "online since the first update"
  );
  assert_eq!(lists.objects[0].section, "stalker");

  let state: &GameState = stepper.get_state();

  assert_eq!(
    report.status,
    state
      .world
      .stores
      .alife
      .get_status(&state.static_data.alife, &state.world.objects),
    "the status alife_status reads"
  );
}

#[test]
fn reads_the_squads_with_members_online_by_their_nearest_member_and_their_smart_by_name() {
  let stepper: LoopStepper<GameState> = stepped_field();
  let lists: GameAlifeLists = GameAlifeRead::PANEL
    .read(&stepper)
    .lists
    .expect("the player stands somewhere");

  assert_eq!(lists.squads.len(), 1);

  let squad: &GameAlifeNearSquad = &lists.squads[0];

  assert_eq!(squad.name, "zat_squad");
  assert_eq!(squad.online, 2);
  assert_eq!(squad.members, 2);
  assert_eq!(squad.smart.as_deref(), Some("zat_smart"));
  assert_eq!(squad.distance, 30.0);
  assert!(lists.objects.len() <= 50);
}

#[test]
fn reads_no_lists_for_the_console() {
  let report: GameAlifeReport = GameAlifeRead::STATUS.read(&stepped_field());

  assert_eq!(report.lists, Some(GameAlifeLists::default()));
  assert!(report.status.online > 0);
}

#[test]
fn reads_no_lists_where_the_registry_holds_no_record_of_the_player() {
  let mut field: GameState = state();

  // The loop faults stepping a game without its player's record, so it is read before any step.
  field.world.player = ObjectId::of_index(9_999);

  let report: GameAlifeReport = GameAlifeRead::PANEL.read(&LoopStepper::new(Duration::from_millis(10), field));

  assert_eq!(report.lists, None, "nothing to measure distances from");
  assert_eq!(report.status.objects, 51, "the status is read all the same");
}
