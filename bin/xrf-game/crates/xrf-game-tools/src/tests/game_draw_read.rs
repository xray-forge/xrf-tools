//! State read for drawing: squads, smart terrains, switch distances, volumes and ladders.

use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeSet;
use xrf_game_graph::LevelId;
use xrf_game_loop::LoopStepper;
use xrf_game_movement::MovementLadder;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry, PlacementKey, TeleportCause};
use xrf_game_server::GameRead;
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{LEVEL, NEXT_LEVEL, player_id, record, state};
use xrf_game_volumes::{LevelVolume, VolumeIndex, VolumeOccupant, VolumePart, VolumePartShape};
use xrf_math::glam::{Mat3, Vec3};

use crate::draw::game_draw_kind::GameDrawKind;
use crate::draw::game_draw_overlays::GameDrawOverlays;
use crate::read::draw::game_draw_read::GameDrawRead;
use crate::read::draw::game_draw_report::GameDrawReport;
use crate::read::draw::game_draw_squad::GameDrawSquad;
use crate::read::draw::game_draw_switch::GameDrawSwitch;

fn create(objects: &mut ObjectRegistry, name: &str, entity: &str, position: Vec3, level: LevelId) -> ObjectId {
  objects
    .create(record(String::from(name), entity, position), Some(level))
    .expect("an id")
}

fn squads_state() -> GameState {
  let mut state: GameState = state();
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let smart: ObjectId = create(objects, "smart", "smart_terrain", Vec3::new(40.0, 1.0, 40.0), *LEVEL);
  let squad: ObjectId = create(objects, "squad", "squad", Vec3::new(5.0, 0.0, 5.0), *LEVEL);
  let away: ObjectId = create(objects, "away", "squad", Vec3::new(9.0, 0.0, 9.0), *NEXT_LEVEL);

  assert!(objects.form_group(squad, Some(smart)));
  assert!(objects.form_group(away, Some(smart)));
  assert!(objects.join_group(squad, ObjectId::of_index(1)));
  objects.bring_online(ObjectId::of_index(1), 1);

  state
}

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

  assert_eq!(report.level, Some(*LEVEL));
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

  // The actor's record is away from the camera, as while a free camera flies.
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let place: ObjectPlace = ObjectPlace {
    position: actor,
    ..objects.get_place(player_id()).expect("the actor's place")
  };

  assert!(objects.teleport_to(player_id(), place, TeleportCause::Pose));

  let report: GameDrawReport = read(state, &[GameDrawKind::Switch]);
  let switch: GameDrawSwitch = report.switch.expect("the switch");

  assert_eq!(switch.actor, actor);
  assert!(switch.online_distance > 0.0 && switch.offline_distance > switch.online_distance);
  // The squads and the smart terrain do not switch by distance, so only stalkers and the actor are listed.
  assert_eq!(switch.online, [Vec3::new(0.0, 0.0, 20.0)]);
  assert!(switch.offline.len() >= 50);
  assert!(report.squads.is_empty() && report.smarts.is_empty(), "not asked");
}

#[test]
fn reads_the_volumes_of_the_shown_level_and_which_hold_somebody_only_when_asked() {
  let mut state: GameState = state();
  let camp: PlacementKey = PlacementKey::new(None, "camp").expect("a name");
  let volume: LevelVolume = LevelVolume::place(
    camp.clone(),
    Vec3::ZERO,
    Vec3::ZERO,
    &VolumePart {
      shapes: vec![VolumePartShape::Sphere {
        center: Vec3::ZERO,
        radius: 2.0,
      }],
    },
  )
  .expect("a volume");

  state.level.volumes = VolumeIndex::new(vec![volume.clone()]);
  state.world.stores.volumes.replace(
    vec![VolumeOccupant {
      creature: player_id(),
      volume: ObjectId::of_index(1),
      placement: camp.clone(),
    }],
    &mut Vec::new(),
  );

  let stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);
  let read = |kind: GameDrawKind| {
    GameDrawRead {
      kinds: BTreeSet::from([kind]),
    }
    .read(&stepper)
  };
  let report: GameDrawReport = read(GameDrawKind::Volumes);

  assert_eq!(report.volumes.as_deref(), Some([volume].as_slice()));
  assert_eq!(report.occupied, BTreeSet::from([camp]));

  let other: GameDrawReport = read(GameDrawKind::Smarts);

  assert!(other.volumes.is_none() && other.occupied.is_empty(), "not asked");
}

#[test]
fn reads_the_ladders_of_the_shown_level_only_when_asked_and_draws_each_box_and_climbing_side() {
  let mut state: GameState = state();
  let ladder: MovementLadder = MovementLadder::new(
    PlacementKey::new(None, "ladder").expect("a name"),
    Vec3::new(3.0, 2.0, 1.0),
    Mat3::IDENTITY,
    Vec3::new(0.3, 2.0, 0.25),
  );

  state.level.contents.ladders = Arc::from([ladder.clone()]);

  let stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);
  let read = |kinds: &[GameDrawKind]| {
    GameDrawRead {
      kinds: kinds.iter().copied().collect::<BTreeSet<GameDrawKind>>(),
    }
    .read(&stepper)
  };

  assert!(read(&[GameDrawKind::Smarts]).ladders.is_empty(), "not asked");

  let report: GameDrawReport = read(&[GameDrawKind::Ladders]);

  assert_eq!(report.ladders, [ladder]);
  // One line overlay for the box and climbing side, and one disc overlay for the climbing points.
  assert_eq!(GameDrawOverlays::draw_ladders(&report.ladders).len(), 2);
}
