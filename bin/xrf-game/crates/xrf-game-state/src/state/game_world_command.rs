use serde::{Deserialize, Serialize};
use xrf_game_movement::MovementCamera;
use xrf_game_navigation::PatrolCommand;
use xrf_game_objects::EntityName;

use crate::difficulty::difficulty_command::DifficultyCommand;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_attribute_command::GameAttributeCommand;
use crate::state::game_effect_command::GameEffectCommand;
use crate::state::game_emit_event_command::GameEmitEventCommand;
use crate::state::game_enter_state_command::GameEnterStateCommand;
use crate::state::game_explode_command::GameExplodeCommand;
use crate::state::game_hit_command::GameHitCommand;
use crate::state::game_knockdown_command::GameKnockdownCommand;
use crate::state::game_launch_command::GameLaunchCommand;
use crate::state::game_loadout_command::GameLoadoutCommand;
use crate::state::game_spawn_command::GameSpawnCommand;
use crate::state::game_throw_command::GameThrowCommand;
use crate::state::level::game_level_entry::GameLevelEntry;
use crate::time::game_time_command::GameTimeCommand;

/// Change of the world outside any creature's controller, made by a developer, a script or the game's flow. `L` is the
/// payload of a level replacement, as in [`crate::GameCommand`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GameWorldCommand<L = Box<GameLevelEntry>> {
  /// Places the player's camera. A walking actor moves there with its feet below the standing eye height, faces as the
  /// camera does and then falls as physics allows.
  Pose(MovementCamera),
  /// Toggles the player between walking and flying, like noclip.
  Noclip,
  /// Changes game time: its factor, or an advance to a time of day.
  Time(GameTimeCommand),
  /// Starts or ends a creature's patrol walk.
  Patrol(PatrolCommand),
  /// Replaces the played level from the next tick, with the player at its arrival and game progress kept.
  ReplaceLevel(L),
  /// Creates a monster or stalker online ahead of the player.
  Spawn(GameSpawnCommand),
  /// Orders a creature to attack another, with its firearm or a monster's body, or to stop.
  Attack(GameAttackCommand),
  /// Hits a creature, as a script or the console asks, with no weapon.
  Hit(GameHitCommand),
  /// Throws a creature off its feet with a velocity.
  Launch(GameLaunchCommand),
  /// Knocks a creature down, its limp body thrown with a velocity.
  Knockdown(GameKnockdownCommand),
  /// Staggers a creature, by raw id, as hits that wore it down do.
  Stagger(u64),
  /// Sets off an explosion at a position.
  Explode(GameExplodeCommand),
  /// Throws a new projectile from the player's eye along the view.
  Throw(GameThrowCommand),
  /// Creates a new item of `entity` held by `owner`, as a script's `alife():create` with a parent.
  Give { owner: u64, entity: EntityName },
  /// Gives a creature a loadout, in place of what it holds or beside it.
  GiveLoadout(GameLoadoutCommand),
  /// Puts an effect on a creature, or takes effects off it.
  ChangeEffects(GameEffectCommand),
  /// Sets a stored attribute of a creature, as how fed it is.
  SetAttribute(GameAttributeCommand),
  /// Changes a difficulty of the game from the next ticks on, as X-Ray's options menu does in play; saves keep it.
  ChangeDifficulty(DifficultyCommand),
  /// Sets the fact named `fact` to the value its text writes, `true` for a boolean without one.
  SetFact { fact: String, value: Option<String> },
  /// Makes a state machine enter a state on the next tick, whatever state it is in.
  EnterState(GameEnterStateCommand),
  /// Emits an event for the world's rules and state machines alone, as if it had happened.
  EmitEvent(GameEmitEventCommand),
}

impl<L> GameWorldCommand<L> {
  /// Returns the command with its level payload borrowed and everything else copied.
  pub(crate) fn borrow_level(&self) -> GameWorldCommand<&L> {
    match self {
      Self::Pose(camera) => GameWorldCommand::Pose(*camera),
      Self::Noclip => GameWorldCommand::Noclip,
      Self::Time(command) => GameWorldCommand::Time(*command),
      Self::Patrol(command) => GameWorldCommand::Patrol(command.clone()),
      Self::ReplaceLevel(level) => GameWorldCommand::ReplaceLevel(level),
      Self::Spawn(command) => GameWorldCommand::Spawn(command.clone()),
      Self::Attack(command) => GameWorldCommand::Attack(*command),
      Self::Hit(command) => GameWorldCommand::Hit(command.clone()),
      Self::Launch(command) => GameWorldCommand::Launch(*command),
      Self::Knockdown(command) => GameWorldCommand::Knockdown(*command),
      Self::Stagger(creature) => GameWorldCommand::Stagger(*creature),
      Self::Explode(command) => GameWorldCommand::Explode(command.clone()),
      Self::Throw(command) => GameWorldCommand::Throw(command.clone()),
      Self::Give { owner, entity } => GameWorldCommand::Give {
        owner: *owner,
        entity: entity.clone(),
      },
      Self::GiveLoadout(command) => GameWorldCommand::GiveLoadout(command.clone()),
      Self::ChangeEffects(command) => GameWorldCommand::ChangeEffects(command.clone()),
      Self::SetAttribute(command) => GameWorldCommand::SetAttribute(command.clone()),
      Self::ChangeDifficulty(command) => GameWorldCommand::ChangeDifficulty(command.clone()),
      Self::SetFact { fact, value } => GameWorldCommand::SetFact {
        fact: fact.clone(),
        value: value.clone(),
      },
      Self::EnterState(command) => GameWorldCommand::EnterState(command.clone()),
      Self::EmitEvent(command) => GameWorldCommand::EmitEvent(command.clone()),
    }
  }

  /// Returns the command with its level payload converted by `turn` and everything else unchanged.
  ///
  /// # Errors
  ///
  /// Returns the error of `turn`.
  pub(crate) fn try_map_level<M, E>(self, turn: impl FnOnce(L) -> Result<M, E>) -> Result<GameWorldCommand<M>, E> {
    Ok(match self {
      Self::Pose(camera) => GameWorldCommand::Pose(camera),
      Self::Noclip => GameWorldCommand::Noclip,
      Self::Time(command) => GameWorldCommand::Time(command),
      Self::Patrol(command) => GameWorldCommand::Patrol(command),
      Self::ReplaceLevel(level) => GameWorldCommand::ReplaceLevel(turn(level)?),
      Self::Spawn(command) => GameWorldCommand::Spawn(command),
      Self::Attack(command) => GameWorldCommand::Attack(command),
      Self::Hit(command) => GameWorldCommand::Hit(command),
      Self::Launch(command) => GameWorldCommand::Launch(command),
      Self::Knockdown(command) => GameWorldCommand::Knockdown(command),
      Self::Stagger(creature) => GameWorldCommand::Stagger(creature),
      Self::Explode(command) => GameWorldCommand::Explode(command),
      Self::Throw(command) => GameWorldCommand::Throw(command),
      Self::Give { owner, entity } => GameWorldCommand::Give { owner, entity },
      Self::GiveLoadout(command) => GameWorldCommand::GiveLoadout(command),
      Self::ChangeEffects(command) => GameWorldCommand::ChangeEffects(command),
      Self::SetAttribute(command) => GameWorldCommand::SetAttribute(command),
      Self::ChangeDifficulty(command) => GameWorldCommand::ChangeDifficulty(command),
      Self::SetFact { fact, value } => GameWorldCommand::SetFact { fact, value },
      Self::EnterState(command) => GameWorldCommand::EnterState(command),
      Self::EmitEvent(command) => GameWorldCommand::EmitEvent(command),
    })
  }
}
