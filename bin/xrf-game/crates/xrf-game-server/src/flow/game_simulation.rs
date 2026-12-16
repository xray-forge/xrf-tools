use std::sync::Arc;
use std::sync::mpsc::Receiver;

use xrf_error::XrfResult;
use xrf_game_contract::MovementHeading;
use xrf_game_loop::{GameLoop, LoopError, LoopEvent, LoopFrame, LoopPace, LoopStatus};
use xrf_game_movement::{MovementEvent, MoverEvent};
use xrf_game_objects::ObjectId;
use xrf_game_save::{SaveFile, SaveRead};
use xrf_game_state::{GameCommand, GameControl, GameControlCommand, GameEvent, GameFrame, GameState};

use crate::console::game_server_game::GameServerGame;
use crate::flow::game_level_entered::GameLevelEntered;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::save::file::game_save_context::GameSaveContext;
use crate::save::file::game_save_load::GameSaveLoad;
use crate::save::game_save_load_report::GameSaveLoadReport;
use crate::save::game_save_restored::GameSaveRestored;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::session::record::game_replay_verdict::{GameReplayVerdict, GameReplayVerdictSlot};

/// The running game's simulation, with no window: its loop over the state, the level it stands on and the levels it
/// moves to, the recording it writes or replays, what its saves name it by, and the gameplay log and A-Life history
/// kept from the loop's events. Dropping it joins the loop's thread.
pub struct GameSimulation {
  /// The loop stepping the game's state on its own thread.
  game_loop: GameLoop<GameState>,
  /// The player, the creature a person's keys and windows control.
  player: ObjectId,
  /// The game's level as the load or the level change named it.
  level: String,
  /// Levels the game's level came after (`GameFrame::level_entered`), so a frame entering another is told apart.
  entered: u32,
  /// Reads the levels the game moves to.
  levels: GameLevelLoader,
  /// Seed the game was created with, kept so it is read without asking the loop.
  seed: u64,
  /// Recording the game writes or replays; `None` for a live one. Never the loop's.
  recording: Option<GameRecordingRequest>,
  /// Verdict a replay's check sets at the recording's end; `None` without a replay.
  replay_verdict: Option<GameReplayVerdictSlot>,
  /// What the game's saves name it by.
  save_context: Arc<GameSaveContext>,
  /// A-Life history from the events taken, dropped with the game.
  alife_history: GameAlifeHistory,
}

impl GameSimulation {
  /// Starts the loop over `session`'s state from the session's tick, from now.
  ///
  /// # Errors
  ///
  /// Returns an error when the loop thread cannot be started.
  pub(crate) fn start(session: GameSession) -> XrfResult<Self> {
    let GameSession {
      state,
      loop_session,
      recording,
      replay_verdict,
      level,
      levels,
      save_context,
      tick,
    } = session;
    let seed: u64 = state.world.random.get_seed();
    let player: ObjectId = state.world.player;
    let entered: u32 = state.level.entered;

    Ok(Self {
      game_loop: state.start_loop(tick, loop_session)?,
      player,
      level,
      entered,
      levels,
      seed,
      recording,
      replay_verdict,
      save_context,
      alife_history: GameAlifeHistory::default(),
    })
  }

  /// Takes the game's level, `name`, which the loop entered after `entered` levels.
  pub(crate) fn set_level(&mut self, name: String, entered: u32) {
    self.level = name;
    self.entered = entered;
  }

  /// Takes the levels the loop entered, `entered`, as passed though no level was taken for them: a level that did not
  /// load is not read again, nor a restored save's own level.
  pub(crate) fn pass_level(&mut self, entered: u32) {
    self.entered = entered;
  }

  /// Returns the level the latest frame stands on when it is not the game's level; `None` while the game's level is the
  /// loop's, or for a level the graph does not name.
  pub(crate) fn find_level_entered(&self) -> Option<GameLevelEntered> {
    let frame: Arc<LoopFrame<GameFrame>> = self.get_latest()?;

    if frame.state.level_entered == self.entered {
      return None;
    }

    let graph_level: u8 = frame.state.graph_level?;
    let name: &str = self
      .levels
      .get_graph()
      .get_levels()
      .iter()
      .find(|level| level.id == graph_level)
      .map(|level| level.name.as_str())?;

    Some(GameLevelEntered {
      name: name.to_owned(),
      entered: frame.state.level_entered,
    })
  }

  /// Takes the verdict of a replay that reached its recording's end and was asked to end the run there
  /// (`--exit-at-end`), once; `None` before the end, after the take, or for any other game.
  pub(crate) fn take_ended_replay(&mut self) -> Option<GameReplayVerdict> {
    let is_exit_at_end: bool = matches!(
      self.recording,
      Some(GameRecordingRequest::Replay {
        is_exit_at_end: true,
        ..
      })
    );

    if !is_exit_at_end {
      return None;
    }

    let verdict: GameReplayVerdict = self.replay_verdict.as_ref()?.get().cloned()?;

    self.replay_verdict = None;

    Some(verdict)
  }

  /// Takes the loop's events since the last call, in order, the one drain of them: logs gameplay (jumps, landings,
  /// weapons, deaths, bullets, damage, searches, effects and uses) and keeps A-Life events in the history with their
  /// tick. Returns every event taken, for a run that shows the game to play.
  pub(crate) fn take_events(&mut self) -> Vec<LoopEvent<GameEvent>> {
    let events: Vec<LoopEvent<GameEvent>> = self.game_loop.get_events().take();

    for told in &events {
      match &told.event {
        GameEvent::Movement(MoverEvent {
          mover,
          event: MovementEvent::Jump(jump),
        }) => {
          log::debug!("Creature {mover} jumped at tick {} from {}", told.tick, jump.feet);
        }
        GameEvent::Movement(MoverEvent {
          mover,
          event: MovementEvent::Landing(landing),
        }) => {
          let crash: String = landing
            .crash
            .map_or_else(String::new, |crash| format!(", crashed with power {:.3}", crash.power));

          log::debug!(
            "Creature {mover} landed at tick {} at {:.2} m/s on {}{crash}",
            told.tick,
            landing.speed,
            landing.feet
          );
        }
        GameEvent::Weapon(event) => {
          log::debug!(
            "Weapon {} '{}' at tick {}: {:?}",
            event.weapon,
            event.section,
            told.tick,
            event.kind
          );
        }
        GameEvent::Death(death) => {
          log::info!("Creature {} died at tick {}", death.creature, told.tick);
        }
        GameEvent::Bullet(hit) => {
          let target: String = hit.target.map_or_else(String::new, |target| {
            format!(" of object {} bone {}", target.object, target.bone)
          });

          log::debug!(
            "Bullet of weapon {} at tick {}: {:?} on material {}{target} at {:.2} with power {:.3}",
            hit.weapon,
            told.tick,
            hit.outcome,
            hit.material,
            hit.point,
            hit.power
          );
        }
        GameEvent::Damage(damage) => {
          log::debug!(
            "Damage to object {} at tick {}: {:?} {:.3} on {}, lost {:.3}, wound {:.3}, health {:.3}",
            damage.hit.target,
            told.tick,
            damage.hit.kind,
            damage.hit.power,
            damage.hit.bone.as_deref().unwrap_or("none"),
            damage.lost,
            damage.wound,
            damage.health
          );
        }
        GameEvent::Search(search) => {
          log::debug!(
            "Creature {} searches {} at tick {}",
            search.owner,
            search.holder,
            told.tick
          );
        }
        GameEvent::Effect(event) => log::debug!("Effect at tick {}: {event:?}", told.tick),
        GameEvent::Use(used) => log::debug!("Use at tick {}: {used:?}", told.tick),
        GameEvent::Alife(event) => self.alife_history.keep(told.tick, *event),
        // Steps are heard through the sound cues the loop chose for them, sounds and shots are only shown.
        GameEvent::Movement(MoverEvent {
          event: MovementEvent::Step(_),
          ..
        })
        | GameEvent::Sound(_)
        | GameEvent::Shot(_) => {}
      }
    }

    events
  }

  /// Asks the loop to put the save shown by `name`, `read` from its store, in place of its state between ticks and step
  /// on from the tick it was saved at, answering what the load says of it.
  pub(crate) fn restore_saved(&self, name: String, read: SaveRead) -> Receiver<XrfResult<GameSaveRestored>> {
    let SaveRead {
      file: SaveFile {
        header,
        thumbnail: _,
        body,
      },
      backup_reason,
    } = read;
    let context: Arc<GameSaveContext> = Arc::clone(&self.save_context);
    let tick: u64 = header.moment.tick;

    self.game_loop.restore(tick, move |state: &mut GameState| {
      let load: GameSaveLoad = GameSaveLoad::apply(state, &header, &body, &context)?;

      Ok(GameSaveRestored {
        loaded: GameSaveLoadReport {
          name,
          tick,
          differences: load.differences.iter().map(ToString::to_string).collect(),
          notes: load.notes.iter().map(ToString::to_string).collect(),
          proof: load.proof,
          backup_reason,
        },
        heading: state.get_player_heading(),
        entered: state.level.entered,
      })
    })
  }

  /// Sends `command` to the loop (`GameLoop::send`).
  ///
  /// # Errors
  ///
  /// Returns why the loop refused it, a replay running or the loop stopped; the command is dropped.
  pub(crate) fn send(&self, command: GameCommand) -> Result<(), LoopError> {
    self.game_loop.send(command)
  }

  /// Sends `control` to the loop for the player, the one place the creature a person's keys and windows control is
  /// named.
  ///
  /// # Errors
  ///
  /// Returns why the loop refused it, a replay running or the loop stopped; the control is dropped.
  pub fn send_player(&self, control: GameControl) -> Result<(), LoopError> {
    self.send(GameCommand::Control(GameControlCommand {
      creature: self.player.get_raw(),
      control,
    }))
  }

  /// Returns whether the loop steps, or how it ended.
  pub(crate) fn get_status(&self) -> LoopStatus {
    self.game_loop.get_snapshots().get_status()
  }

  /// Lends the game to a line of the server's commands: its loop, A-Life history and save context.
  pub fn lend_console(&self) -> GameServerGame<'_> {
    GameServerGame {
      game_loop: &self.game_loop,
      alife_history: &self.alife_history,
      save_context: &self.save_context,
    }
  }

  /// Returns the game loop, read between ticks by the control endpoint and developer panels.
  pub fn get_loop(&self) -> &GameLoop<GameState> {
    &self.game_loop
  }

  /// Returns the latest loop frame; `None` before the first.
  pub fn get_latest(&self) -> Option<Arc<LoopFrame<GameFrame>>> {
    self.game_loop.get_snapshots().get_latest()
  }

  /// Returns the loop pace: ticking, held still or stepping.
  pub fn get_pace(&self) -> LoopPace {
    self.game_loop.get_snapshots().get_pace()
  }

  /// Returns the replayed player heading; `None` once the replay ended or without a replay.
  pub fn get_replayed_heading(&self) -> Option<MovementHeading> {
    if !self.game_loop.is_replaying() {
      return None;
    }

    self.get_latest().map(|frame| frame.state.camera.get_heading())
  }

  /// Returns the player.
  pub fn get_player(&self) -> ObjectId {
    self.player
  }

  /// Returns the game's level as the load or the level change named it.
  pub fn get_level(&self) -> &str {
    &self.level
  }

  /// Returns how many levels the game's level came after.
  pub(crate) fn get_entered(&self) -> u32 {
    self.entered
  }

  /// Returns the reader of the levels the game moves to.
  pub(crate) fn get_levels(&self) -> &GameLevelLoader {
    &self.levels
  }

  /// Lists the game graph's level names, in graph order.
  pub fn list_level_names(&self) -> Vec<String> {
    self
      .levels
      .get_graph()
      .get_levels()
      .iter()
      .map(|level| level.name.clone())
      .collect()
  }

  /// Returns the seed every random draw is keyed by.
  pub fn get_seed(&self) -> u64 {
    self.seed
  }

  /// Returns the recording the game writes or replays; `None` for a live one.
  pub fn get_recording(&self) -> Option<&GameRecordingRequest> {
    self.recording.as_ref()
  }

  /// Returns what the game's saves name it by.
  pub(crate) fn get_save_context(&self) -> &Arc<GameSaveContext> {
    &self.save_context
  }

  /// Returns the A-Life history since the game began, with its last events as taken.
  pub fn get_alife_history(&self) -> &GameAlifeHistory {
    &self.alife_history
  }
}
