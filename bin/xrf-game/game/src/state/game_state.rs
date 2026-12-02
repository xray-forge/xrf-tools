use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::{AlifeContext, AlifeEvent};
use xrf_game_hooks::HookRegistry;
use xrf_game_loop::{LoopOutcome, LoopSpan, LoopSpans, LoopState, LoopSystem, LoopTime};
use xrf_game_movement::{Movement, MovementContext, MovementEvent, WalkState};
use xrf_game_objects::{ObjectPlace, ObjectRecord, ObjectRegistry, StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::state::game_command::GameCommand;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_frame::GameFrame;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_pose::GamePose;
use crate::state::game_progress::GameProgress;

/// Composition root of the game systems that the loop steps: each command goes to its system, systems step in a fixed
/// order, and each gets its context from here rather than looking it up. Data lives for the game (`progress`,
/// `movement`, `hooks`) or for the played level (`level`, replaced whole on a level change). A new system adds a field,
/// a command route, its hook points at game start, a context line in `step` and its line in `hand_on_lifecycle`.
#[derive(Debug)]
pub struct GameState {
  pub progress: GameProgress,
  pub level: GameLevelState,
  pub movement: Movement,
  pub hooks: HookRegistry,
}

impl GameState {
  /// Player movement span in a step, as loop readouts name it.
  pub(crate) const MOVEMENT: LoopSpan = LoopSpan::new(0, "movement");

  /// Level physics step span.
  pub(crate) const PHYSICS: LoopSpan = LoopSpan::new(1, "physics step");

  /// A-Life switch, schedule and hooks span.
  pub(crate) const ALIFE: LoopSpan = LoopSpan::new(2, "alife");

  /// Teleports the player record to the movement feet on the played graph level (`None` when the graph lacks it), so
  /// the registry level index and every actor position reader agree with the played level. A level start names no game
  /// or level vertex, so the record holds none. Returns `false`, teleporting nothing, when the game has no player
  /// record.
  pub(crate) fn teleport_player(&mut self) -> bool {
    let Some(standing) = self.progress.objects.get_place(self.progress.player) else {
      return false;
    };

    // todo: find the game and level vertices the player stands on once a system or a save reads them.
    self.progress.objects.teleport_to(
      self.progress.player,
      ObjectPlace {
        position: self.movement.get_feet(),
        direction: standing.direction,
        level: self.level.graph_level,
        game_vertex: None,
        level_vertex: None,
      },
    )
  }

  /// Routes `command` to its system.
  fn route(&mut self, command: GameCommand) -> LoopOutcome<GameError> {
    match command {
      GameCommand::Movement(command) => self.movement.apply(command).map_refusal(|never| match never {}),
      GameCommand::Time(command) => self.progress.time.apply(command).map_refusal(GameError::Time),
      GameCommand::ReplaceLevel(entry) => {
        log::info!(
          "Game moves to graph level {:?}, {} ms of game time in",
          entry.level.graph_level,
          self.progress.time.get_elapsed()
        );
        self.level = entry.level;
        self.movement.enter_level(entry.start);
        // A game holding no record of its player faults at its next step, whose write needs it.
        self.teleport_player();

        LoopOutcome::Taken
      }
    }
  }
}

impl StateDigest for GameState {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      progress,
      level,
      movement,
      // Functions, not data: each point holds its default from the game's start and no step writes one; whether a point
      // was replaced is told to readers alone and steers no step.
      // todo: digest what a script's hook keeps between calls once scripts replace hooks, as such state steers the
      //  steps unseen by the digest.
      hooks: _,
    } = self;

    progress.digest(hasher);
    level.digest(hasher);
    movement.digest(hasher);
  }
}

impl LoopState for GameState {
  type Command = GameCommand;
  type Frame = GameFrame;
  type Event = GameEvent;
  type Error = GameError;

  const SPANS: &'static [LoopSpan] = &[Self::MOVEMENT, Self::PHYSICS, Self::ALIFE];

  /// Routes `command` to its system, then hands on what it did to objects.
  fn apply(&mut self, command: GameCommand) -> LoopOutcome<GameError> {
    let outcome: LoopOutcome<GameError> = self.route(command);

    self.hand_on_lifecycle();

    outcome
  }

  /// Steps movement in the level physics, then physics bodies, game time and A-Life, which sees the player after this
  /// tick's move. What a system lending the registry did to objects is handed on before the next one steps. Events go to
  /// `events`, A-Life's after its own hooks heard them. Each system is timed as its span through `spans`, which no
  /// system receives.
  fn step(&mut self, time: &LoopTime, events: &mut Vec<GameEvent>, spans: &mut LoopSpans<'_>) -> XrfResult<()> {
    let mut movement_events: Vec<MovementEvent> = Vec::new();

    {
      xrf_profiler::scope!("movement");
      let _timed = spans.time(Self::MOVEMENT);

      self.movement.step(
        time,
        MovementContext {
          physics: &mut self.level.physics,
          objects: &mut self.progress.objects,
          player: self.progress.player,
          events: &mut movement_events,
        },
      )?;
    }
    events.extend(movement_events.into_iter().map(GameEvent::Movement));
    self.hand_on_lifecycle();

    {
      xrf_profiler::scope!("physics step");
      let _timed = spans.time(Self::PHYSICS);

      self.level.physics.step(time.step.as_secs_f32())?;
    }

    self.progress.time.advance(time.step);

    let GameProgress {
      objects, alife, player, ..
    } = &mut self.progress;
    let actor: Vec3 = objects
      .get_records()
      .get(*player)
      .ok_or_else(|| XrfError::new_unexpected_error(format!("the game holds no record of its player {player}")))?
      .position;
    let mut alife_events: Vec<AlifeEvent> = Vec::new();

    {
      xrf_profiler::scope!("alife");
      let _timed = spans.time(Self::ALIFE);

      alife.step(
        time,
        AlifeContext {
          objects,
          hooks: &self.hooks,
          level: self.level.graph_level,
          actor,
          events: &mut alife_events,
        },
      )?;
    }
    events.extend(alife_events.into_iter().map(GameEvent::Alife));
    self.hand_on_lifecycle();

    Ok(())
  }

  fn get_frame(&self) -> GameFrame {
    xrf_profiler::scope!("game frame");

    let objects: &ObjectRegistry = &self.progress.objects;
    let walk: &WalkState = self.movement.get_walk();

    GameFrame {
      camera: *self.movement.get_camera(),
      teleports: objects.get_teleports(self.progress.player),
      held: *self.movement.get_input(),
      feet: self.movement.get_feet(),
      mode: self.movement.get_mode(),
      stance: walk.stance,
      gait: walk.footing.map(|footing| footing.pace),
      // Read, never stepped: a frame is presentation's copy and changes nothing it reads.
      ground: walk
        .character
        .and_then(|character| self.level.physics.get_character(character).ok())
        .map(|character| character.ground),
      time_of_day: self.progress.time.get_time_of_day(),
      elapsed: self.progress.time.get_elapsed(),
      time_factor: self.progress.time.get_clock().factor,
      poses: objects
        .get_online()
        .iter()
        .filter_map(|(id, _)| {
          let record: &ObjectRecord = objects.get_records().get(id)?;

          Some(GamePose {
            id,
            position: record.position,
            direction: record.direction,
            holder: objects.get_parent(id),
            teleports: objects.get_teleports(id),
          })
        })
        .collect(),
    }
  }
}
