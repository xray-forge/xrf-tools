//! The drawing's read of the state: the squads and smart terrains on the shown level, and the switch weighed from the
//! actor's record.

use std::collections::BTreeSet;
use std::time::Duration;

use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::draw::game_draw_kind::GameDrawKind;
use crate::read::draw::game_draw_read::GameDrawRead;
use crate::read::draw::game_draw_report::GameDrawReport;
use crate::read::draw::game_draw_squad::GameDrawSquad;
use crate::read::draw::game_draw_switch::GameDrawSwitch;
use crate::read::game_read::GameRead;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{LEVEL, player_id, record, state};

/// Another level than the one shown.
const ELSEWHERE: u8 = 3;

/// Creates `class` named `name` at `position` on `level` in `objects`.
fn create(objects: &mut ObjectRegistry, name: &str, class: ClsId, position: Vec3, level: u8) -> ObjectId {
  objects
    .create(record(String::from(name), class, position, u16::MAX), Some(level))
    .expect("an id")
}

/// The test field with a smart terrain and a squad assigned to it, stalker 1 its member and online, on the shown
/// level, and a squad assigned to the same smart terrain on another level.
fn squads_state() -> GameState {
  let mut state: GameState = state();
  let objects: &mut ObjectRegistry = &mut state.progress.objects;
  let smart: ObjectId = create(objects, "smart", ClsId::SmrtTrrn, Vec3::new(40.0, 1.0, 40.0), LEVEL);
  let squad: ObjectId = create(objects, "squad", ClsId::OnOffS, Vec3::new(5.0, 0.0, 5.0), LEVEL);
  let away: ObjectId = create(objects, "away", ClsId::OnOffS, Vec3::new(9.0, 0.0, 9.0), ELSEWHERE);

  assert!(objects.form_group(squad, Some(smart)));
  assert!(objects.form_group(away, Some(smart)));
  assert!(objects.join_group(squad, ObjectId::of_index(1)));
  objects.bring_online(ObjectId::of_index(1), 1);

  state
}

/// `kinds` read of `state`.
fn read(state: GameState, kinds: &[GameDrawKind]) -> GameDrawReport {
  let stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);

  GameDrawRead {
    kinds: kinds.iter().copied().collect::<BTreeSet<GameDrawKind>>(),
  }
  .read(&stepper)
}

#[test]
fn reads_the_squads_on_the_shown_level_with_their_smart_terrains_leaving_out_those_on_other_levels() {
  let report: GameDrawReport = read(squads_state(), &[GameDrawKind::Squads, GameDrawKind::Smarts]);

  assert_eq!(report.level, Some(LEVEL));
  assert_eq!(
    report.squads,
    [GameDrawSquad {
      position: Vec3::new(5.0, 0.0, 5.0),
      is_online: true,
      smart: Some(Vec3::new(40.0, 1.0, 40.0)),
    }]
  );
  assert_eq!(report.smarts, [Vec3::new(40.0, 1.0, 40.0)]);
  assert_eq!(report.switch, None, "not asked");
  assert!(report.graph.is_none(), "not asked");
}

#[test]
fn measures_the_switch_from_the_actor_record_not_the_camera() {
  let mut state: GameState = squads_state();
  let actor: Vec3 = Vec3::new(100.0, 2.0, -30.0);

  // The camera stays at the origin; the actor's record stands elsewhere, as it does while a free camera flies.
  let objects: &mut ObjectRegistry = &mut state.progress.objects;
  let place: ObjectPlace = ObjectPlace {
    position: actor,
    ..objects.get_place(player_id()).expect("the actor's place")
  };

  assert!(objects.teleport_to(player_id(), place));

  let report: GameDrawReport = read(state, &[GameDrawKind::Switch]);
  let switch: GameDrawSwitch = report.switch.expect("the switch");

  assert_eq!(switch.actor, actor);
  assert!(switch.online_distance > 0.0 && switch.offline_distance > switch.online_distance);
  // Stalker 1 online, the other 49 stalkers and the actor offline; the squads and the smart terrain switch otherwise
  // only where their records say so.
  assert_eq!(switch.online, [Vec3::new(0.0, 0.0, 20.0)]);
  assert!(switch.offline.len() >= 50);
  assert!(report.squads.is_empty() && report.smarts.is_empty(), "not asked");
}
