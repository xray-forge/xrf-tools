use std::time::Duration;

use xrf_game_alife::{AlifeContext, AlifeEvent, AlifeHooks};
use xrf_game_hooks::HookRegistry;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::ObjectRegistry;
use xrf_math::glam::Vec3;

use crate::record::game_state_digest::GameStateDigest;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{LEVEL, state};

/// The tests' game with its A-Life stepped once at `tick` over an empty registry: its first update, which weighs and
/// updates nothing, so it differs from another stepped so at another tick only in the ticks its reports carry.
fn stepped_alife_at(tick: u64) -> GameState {
  let mut game: GameState = state();
  let hooks: HookRegistry = AlifeHooks::of_defaults().expect("A-Life's hooks");
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut events: Vec<AlifeEvent> = Vec::new();

  game
    .progress
    .alife
    .step(
      &LoopTime {
        tick,
        ..LoopTime::new(Duration::from_millis(10))
      },
      AlifeContext {
        objects: &mut objects,
        hooks: &hooks,
        level: Some(LEVEL),
        actor: Vec3::ZERO,
        events: &mut events,
      },
    )
    .expect("A-Life steps");

  game
}

#[test]
fn leaves_the_ticks_of_alifes_last_sweep_and_schedule_out_of_the_digest() {
  let early: GameState = stepped_alife_at(0);
  let late: GameState = stepped_alife_at(7);

  assert_eq!(early.progress.alife.get_last_switch().tick, Some(0));
  assert_eq!(late.progress.alife.get_last_switch().tick, Some(7));
  assert_eq!(late.progress.alife.get_last_schedule().tick, Some(7));
  assert_ne!(early.progress.alife, late.progress.alife);
  assert_eq!(
    GameStateDigest::of(100, &early),
    GameStateDigest::of(100, &late),
    "a recording's digests stay as format 2 wrote them"
  );
}
