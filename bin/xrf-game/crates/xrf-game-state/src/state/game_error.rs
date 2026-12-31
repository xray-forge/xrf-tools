use std::fmt;

use xrf_game_facts::FactError;
use xrf_game_inventory::InventoryRefusal;
use xrf_game_movement::MovementError;
use xrf_game_navigation::PatrolError;
use xrf_game_script::StateMachineError;

use crate::difficulty::difficulty_error::DifficultyError;
use crate::state::game_attack_error::GameAttackError;
use crate::state::game_control_error::GameControlError;
use crate::state::game_effect_error::GameEffectError;
use crate::state::game_emit_event_error::GameEmitEventError;
use crate::state::game_explosion_error::GameExplosionError;
use crate::state::game_hit_error::GameHitError;
use crate::state::game_launch_error::GameLaunchError;
use crate::state::game_spawn_error::GameSpawnError;
use crate::state::game_throw_error::GameThrowError;
use crate::state::level::game_level_error::GameLevelError;
use crate::time::game_time_error::GameTimeError;

/// Reason the game state refuses a command, by the system that refused it.
#[derive(Clone, Debug, PartialEq)]
pub enum GameError {
  Control(GameControlError),
  Movement(MovementError),
  Time(GameTimeError),
  Patrol(PatrolError),
  Inventory(InventoryRefusal),
  Level(GameLevelError),
  Spawn(GameSpawnError),
  Attack(GameAttackError),
  Hit(GameHitError),
  Launch(GameLaunchError),
  Explosion(GameExplosionError),
  Throw(GameThrowError),
  Effect(GameEffectError),
  Difficulty(DifficultyError),
  Fact(FactError),
  StateMachine(StateMachineError),
  EmitEvent(GameEmitEventError),
}

impl fmt::Display for GameError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Control(error) => error.fmt(formatter),
      Self::Movement(error) => error.fmt(formatter),
      Self::Attack(error) => error.fmt(formatter),
      Self::Hit(error) => error.fmt(formatter),
      Self::Launch(error) => error.fmt(formatter),
      Self::Explosion(error) => error.fmt(formatter),
      Self::Throw(error) => error.fmt(formatter),
      Self::Time(error) => error.fmt(formatter),
      Self::Patrol(error) => error.fmt(formatter),
      Self::Inventory(refusal) => refusal.fmt(formatter),
      Self::Level(error) => error.fmt(formatter),
      Self::Spawn(error) => error.fmt(formatter),
      Self::Effect(error) => error.fmt(formatter),
      Self::Difficulty(error) => error.fmt(formatter),
      Self::Fact(error) => error.fmt(formatter),
      Self::StateMachine(error) => error.fmt(formatter),
      Self::EmitEvent(error) => error.fmt(formatter),
    }
  }
}
