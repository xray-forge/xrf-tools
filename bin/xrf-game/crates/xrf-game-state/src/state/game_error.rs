use std::fmt;

use xrf_game_inventory::InventoryRefusal;
use xrf_game_movement::MovementError;
use xrf_game_script::GameActionError;

use crate::difficulty::difficulty_error::DifficultyError;
use crate::state::game_control_error::GameControlError;
use crate::state::level::game_level_error::GameLevelError;
use crate::time::game_time_error::GameTimeError;

/// Reason the game state refuses a command, by the system that refused it.
#[derive(Clone, Debug, PartialEq)]
pub enum GameError {
  Control(GameControlError),
  Movement(MovementError),
  Time(GameTimeError),
  Inventory(InventoryRefusal),
  Level(GameLevelError),
  Action(GameActionError),
  Difficulty(DifficultyError),
}

impl fmt::Display for GameError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Control(error) => error.fmt(formatter),
      Self::Movement(error) => error.fmt(formatter),
      Self::Action(error) => error.fmt(formatter),
      Self::Time(error) => error.fmt(formatter),
      Self::Inventory(refusal) => refusal.fmt(formatter),
      Self::Level(error) => error.fmt(formatter),
      Self::Difficulty(error) => error.fmt(formatter),
    }
  }
}
