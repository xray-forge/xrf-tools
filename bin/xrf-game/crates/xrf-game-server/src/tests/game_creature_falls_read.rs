use serde_json::Value;
use xrf_game_loop::LoopStepper;
use xrf_game_movement::Knockdowns;
use xrf_game_objects::ObjectCreature;
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_falls::{fall_state, fallen_stepper};
use xrf_game_state::fixtures::fixture_states::{STEP, walker_id};

use crate::read::falls::game_creature_fall::GameCreatureFall;
use crate::read::falls::game_creature_fall_state::GameCreatureFallState;
use crate::read::falls::game_creature_falls_read::GameCreatureFallsRead;
use crate::read::falls::game_creature_falls_report::GameCreatureFallsReport;
use crate::read::game_read::GameRead;

/// Steps `stepper` until its walker is in `state`, ten seconds at most, and reads it there.
fn read_when(stepper: &mut LoopStepper<GameState>, state: GameCreatureFallState) -> GameCreatureFall {
  for _ in 0..(10.0 / STEP.as_secs_f32()) as usize {
    let report: GameCreatureFallsReport = GameCreatureFallsRead::PANEL.read(stepper);

    if let Some(fall) = report.nearest.iter().find(|fall| fall.state == state) {
      return fall.clone();
    }

    stepper.step([]).expect("a step");
  }

  panic!("the walker never was {}", state.get_name());
}

#[test]
fn reads_nobody_while_all_stand() {
  let stepper: LoopStepper<GameState> = LoopStepper::new(STEP, fall_state());
  let report: GameCreatureFallsReport = GameCreatureFallsRead::PANEL.read(&stepper);

  assert!(report.nearest.is_empty());
  assert_eq!(
    report.describe(),
    [
      String::from("0 falling, 0 lying, 0 pinned, 0 getting up, 0 staggering, 0 worn, 0 dead"),
      format!("0 of {} ragdoll parts falling", Knockdowns::PART_BUDGET)
    ]
  );
}

#[test]
fn reads_one_knocked_down_as_it_falls_lies_and_gets_up() {
  let mut stepper: LoopStepper<GameState> = fallen_stepper();
  let report: GameCreatureFallsReport = GameCreatureFallsRead::PANEL.read(&stepper);
  let falling: GameCreatureFall = read_when(&mut stepper, GameCreatureFallState::Falling);

  assert_eq!((report.falling, falling.id), (1, walker_id()));
  assert_eq!(
    falling.joints.len() + 1,
    report.falling_parts,
    "each part but the root hangs from one"
  );
  assert!(falling.speed_m_per_s > 1.0 && falling.calm_s.is_some() && falling.since_s.is_none());

  let written: Value = serde_json::to_value(&report).expect("written");

  assert_eq!(written["nearest"][0]["state"], "falling");
  assert!(written["nearest"][0]["joints"].is_null(), "drawn, never told");

  let lying: GameCreatureFall = read_when(&mut stepper, GameCreatureFallState::Lying);

  assert!(lying.calm_s.is_none() && lying.since_s.is_some_and(|since| since < 0.1));

  let rising: GameCreatureFall = read_when(&mut stepper, GameCreatureFallState::Rising);

  assert!(rising.since_s.is_some_and(|since| since < 0.1));
}

#[test]
fn reads_one_dead_at_rest_as_dead() {
  let mut stepper: LoopStepper<GameState> = fallen_stepper();

  stepper
    .restore(stepper.get_time().tick, |state: &mut GameState| {
      state
        .world
        .objects
        .set_creature(walker_id(), ObjectCreature { health: 0.0 });

      Ok(())
    })
    .expect("restored");

  let dead: GameCreatureFall = read_when(&mut stepper, GameCreatureFallState::Dead);

  assert_eq!(dead.motion, None);
  assert!(dead.speed_m_per_s < 0.1 && !dead.joints.is_empty());
}
