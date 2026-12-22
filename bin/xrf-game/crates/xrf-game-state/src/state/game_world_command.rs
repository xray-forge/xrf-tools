use serde::{Deserialize, Serialize};
use xrf_game_contract::Difficulty;
use xrf_game_movement::MovementCamera;
use xrf_game_navigation::PatrolCommand;

use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_blast_command::GameBlastCommand;
use crate::state::game_knockdown_command::GameKnockdownCommand;
use crate::state::game_launch_command::GameLaunchCommand;
use crate::state::game_spawn_command::GameSpawnCommand;
use crate::state::level::game_level_entry::GameLevelEntry;
use crate::time::game_time_command::GameTimeCommand;

/// Change of the world past any creature's controller, as a developer, a script or the game's flow makes it. `L` is
/// what a level replacement carries, as [`crate::GameCommand`] says.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GameWorldCommand<L = Box<GameLevelEntry>> {
  /// Places the player's camera, as the control endpoint's pose does; a walking actor moves there with its feet below
  /// the standing eye height and falls as physics allows, facing where the camera faces.
  Pose(MovementCamera),
  /// Toggles the player between walking and flying, like noclip.
  Noclip,
  /// Changes game time: its factor, or an advance to a time of day.
  Time(GameTimeCommand),
  /// Starts or ends a creature's patrol walk.
  Patrol(PatrolCommand),
  /// Replaces the played level from the next tick, placing the player at its start and keeping game progress.
  ReplaceLevel(L),
  /// Creates a monster or stalker online ahead of the player.
  Spawn(GameSpawnCommand),
  /// Tells a creature to attack another, with its firearm or as a monster with its body, or to stop.
  Attack(GameAttackCommand),
  /// Throws a creature off its feet at a velocity.
  Launch(GameLaunchCommand),
  /// Knocks a creature down, its body thrown limp at a velocity.
  Knockdown(GameKnockdownCommand),
  /// Has a creature, by raw id, stagger as from hits that wore it down.
  Stagger(u64),
  /// Sets off a blast at a place.
  Blast(GameBlastCommand),
  /// A new item of `section` is made in `owner`'s hands, as a script's `alife():create` with a parent.
  Give { owner: u64, section: String },
  /// Changes the game's difficulty, as X-Ray's options menu does in play: the ticks after it play by it, and its saves
  /// keep it.
  SetDifficulty(Difficulty),
}

impl<L> GameWorldCommand<L> {
  /// Returns the command with its level replacement's level borrowed, every other command copied.
  pub(crate) fn borrow_level(&self) -> GameWorldCommand<&L> {
    match self {
      Self::Pose(camera) => GameWorldCommand::Pose(*camera),
      Self::Noclip => GameWorldCommand::Noclip,
      Self::Time(command) => GameWorldCommand::Time(*command),
      Self::Patrol(command) => GameWorldCommand::Patrol(command.clone()),
      Self::ReplaceLevel(level) => GameWorldCommand::ReplaceLevel(level),
      Self::Spawn(command) => GameWorldCommand::Spawn(command.clone()),
      Self::Attack(command) => GameWorldCommand::Attack(*command),
      Self::Launch(command) => GameWorldCommand::Launch(*command),
      Self::Knockdown(command) => GameWorldCommand::Knockdown(*command),
      Self::Stagger(creature) => GameWorldCommand::Stagger(*creature),
      Self::Blast(command) => GameWorldCommand::Blast(command.clone()),
      Self::Give { owner, section } => GameWorldCommand::Give {
        owner: *owner,
        section: section.clone(),
      },
      Self::SetDifficulty(difficulty) => GameWorldCommand::SetDifficulty(*difficulty),
    }
  }

  /// Returns the command with its level replacement's level turned by `turn`, every other command as it is.
  ///
  /// # Errors
  ///
  /// Returns `turn`'s error.
  pub(crate) fn try_map_level<M, E>(self, turn: impl FnOnce(L) -> Result<M, E>) -> Result<GameWorldCommand<M>, E> {
    Ok(match self {
      Self::Pose(camera) => GameWorldCommand::Pose(camera),
      Self::Noclip => GameWorldCommand::Noclip,
      Self::Time(command) => GameWorldCommand::Time(command),
      Self::Patrol(command) => GameWorldCommand::Patrol(command),
      Self::ReplaceLevel(level) => GameWorldCommand::ReplaceLevel(turn(level)?),
      Self::Spawn(command) => GameWorldCommand::Spawn(command),
      Self::Attack(command) => GameWorldCommand::Attack(command),
      Self::Launch(command) => GameWorldCommand::Launch(command),
      Self::Knockdown(command) => GameWorldCommand::Knockdown(command),
      Self::Stagger(creature) => GameWorldCommand::Stagger(creature),
      Self::Blast(command) => GameWorldCommand::Blast(command),
      Self::Give { owner, section } => GameWorldCommand::Give { owner, section },
      Self::SetDifficulty(difficulty) => GameWorldCommand::SetDifficulty(difficulty),
    })
  }
}
