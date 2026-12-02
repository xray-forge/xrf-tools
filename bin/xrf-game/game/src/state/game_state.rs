use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::{AlifeContext, AlifeEvent};
use xrf_game_hooks::HookRegistry;
use xrf_game_loop::{LoopOutcome, LoopSpan, LoopSpans, LoopState, LoopSystem, LoopTime};
use xrf_game_movement::{Movement, MovementContext, MovementEvent, WalkState};
use xrf_game_objects::{ObjectPlace, ObjectRecord, ObjectRegistry, StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_frame::GameFrame;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_pose::GamePose;
use crate::state::game_progress::GameProgress;
use crate::state::game_refusal::GameRefusal;

/// The game's systems put together, the composition root the game loop steps: each command goes to its system, the
/// systems step in this order, and each is handed what it needs of the rest from here, as its context, never looking it
/// up. What it holds lives as long as one of two things: the game (`progress`, what a save holds, the player's
/// `movement`, and the `hooks` its systems act through) or the level played (`level`, replaced whole when the game
/// moves to another). Adding a system is a field in the lifetime it shares, a command route, its hook points
/// registered at the game's start, and a line in the step below that builds its context.
#[derive(Debug)]
pub struct GameState {
  pub progress: GameProgress,
  pub level: GameLevelState,
  pub movement: Movement,
  pub hooks: HookRegistry,
}

impl GameState {
  /// The player's movement in a step, as the loop's readouts name it.
  pub(crate) const MOVEMENT: LoopSpan = LoopSpan::new(0, "movement");

  /// The level's physics world stepped.
  pub(crate) const PHYSICS: LoopSpan = LoopSpan::new(1, "physics step");

  /// A-Life's switch, schedule and hooks.
  pub(crate) const ALIFE: LoopSpan = LoopSpan::new(2, "alife");

  /// Places the player's record where movement stands its feet, on the graph level the game plays (none where the game
  /// graph holds no such level), with no way between: a new game's start and a level entered stand the player there
  /// whatever level the spawn or the level left stood it on, so the registry's level index, and every reader asking
  /// where the actor is, agree with the level played. A level's start names no game or level vertex, so the record
  /// holds none. `false`, and nothing placed, where the game holds no record of its player.
  pub(crate) fn place_player(&mut self) -> bool {
    // todo: find the game and level vertices the player stands on once a system or a save reads them.
    self.progress.objects.place_at(
      self.progress.player,
      ObjectPlace {
        position: self.movement.get_feet(),
        level: self.level.graph_level,
        game_vertex: None,
        level_vertex: None,
      },
    )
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
  type Refusal = GameRefusal;

  const SPANS: &'static [LoopSpan] = &[Self::MOVEMENT, Self::PHYSICS, Self::ALIFE];

  fn apply(&mut self, command: GameCommand) -> LoopOutcome<GameRefusal> {
    match command {
      GameCommand::Movement(command) => self.movement.apply(command).map_refusal(|never| match never {}),
      GameCommand::Time(command) => self.progress.time.apply(command).map_refusal(GameRefusal::Time),
      GameCommand::ReplaceLevel(entry) => {
        log::info!(
          "Game moves to graph level {:?}, {} ms of game time in",
          entry.level.graph_level,
          self.progress.time.get_elapsed()
        );
        self.level = entry.level;
        self.movement.enter_level(entry.start);
        // A game holding no record of its player faults at its next step, whose write needs it.
        self.place_player();

        LoopOutcome::Taken
      }
    }
  }

  /// Movement first, walking the player in the level's physics world and writing its place, then the world's bodies,
  /// then the game's time, then A-Life, which weighs where the player stands after this tick's move. What each system
  /// tells goes to `events`, routed as the game's, A-Life's once its own hooks heard it. Each system is timed as its
  /// span through `spans`, which no system is handed.
  fn step(&mut self, time: &LoopTime, events: &mut Vec<GameEvent>, spans: &mut LoopSpans<'_>) -> XrfResult<()> {
    let GameProgress {
      objects,
      alife,
      player,
      time: game_time,
      ..
    } = &mut self.progress;
    let mut movement_events: Vec<MovementEvent> = Vec::new();

    {
      xrf_profiler::scope!("movement");
      let _timed = spans.time(Self::MOVEMENT);

      self.movement.step(
        time,
        MovementContext {
          physics: &mut self.level.physics,
          objects,
          player: *player,
          events: &mut movement_events,
        },
      )?;
    }
    events.extend(movement_events.into_iter().map(GameEvent::Movement));

    {
      xrf_profiler::scope!("physics step");
      let _timed = spans.time(Self::PHYSICS);

      self.level.physics.step(time.step.as_secs_f32())?;
    }

    game_time.advance(time.step);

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

    Ok(())
  }

  fn get_frame(&self) -> GameFrame {
    xrf_profiler::scope!("game frame");

    let objects: &ObjectRegistry = &self.progress.objects;
    let walk: &WalkState = self.movement.get_walk();

    GameFrame {
      camera: *self.movement.get_camera(),
      placements: objects.get_placements(self.progress.player),
      held: *self.movement.get_input(),
      feet: self.movement.get_feet(),
      mode: self.movement.get_mode(),
      stance: walk.stance,
      pace: walk.footing.map(|footing| footing.pace),
      // Read, never stepped: a frame is presentation's copy and changes nothing it reads.
      ground: walk
        .actor
        .and_then(|actor| self.level.physics.get_actor(actor).ok())
        .map(|actor| actor.ground),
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
            placements: objects.get_placements(id),
          })
        })
        .collect(),
    }
  }
}
