use std::sync::Arc;
use std::sync::mpsc::Receiver;

use xrf_error::XrfResult;
use xrf_game_contract::MovementHeading;
use xrf_game_loop::{GameLoop, LoopError, LoopEvent, LoopFrame, LoopPace, LoopStatus, LoopSubscription};
use xrf_game_movement::{MovementEvent, MoverEvent};
use xrf_game_objects::ObjectId;
use xrf_game_save::{SaveFile, SaveRead};
use xrf_game_state::{
  GameCommand, GameCommandKind, GameCommandSource, GameControl, GameControlCommand, GameEvent, GameFrame, GameRules,
  GameRulesModelRead, GameState, GameStaticData,
};

use crate::console::game_server_game::GameServerGame;
use crate::read::events::game_damage_taken::GameDamageTaken;
use crate::read::events::game_effect_change::GameEffectChange;
use crate::read::events::game_event_histories::GameEventHistories;
use crate::save::file::game_save_context::GameSaveContext;
use crate::save::file::game_save_load::GameSaveLoad;
use crate::save::game_save_load_report::GameSaveLoadReport;
use crate::save::game_save_restored::GameSaveRestored;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::session::record::game_replay_verdict::{GameReplayVerdict, GameReplayVerdictSlot};

/// Simulation of the running game, with no window: its loop, level, recording, save context and the histories of its
/// events. Dropping it joins the loop's thread.
pub struct GameSimulation {
  /// Loop that steps the game's state on its own thread.
  game_loop: GameLoop<GameState>,
  /// Creature the player controls.
  player: ObjectId,
  /// Level name from the load or the last level change.
  level: String,
  /// Reader of the levels the game moves to.
  levels: GameLevelLoader,
  /// Seed of the game, kept so reading it needs no request to the loop.
  seed: u64,
  /// Definitions of the game, for the names of what its events tell.
  static_data: Arc<GameStaticData>,
  /// Rules of the game, kept fresh by the loop.
  rules: LoopSubscription<GameRules>,
  /// Recording the game writes or replays; `None` for a live game.
  recording: Option<GameRecordingRequest>,
  /// Verdict set at the end of a replay; `None` without a replay.
  replay_verdict: Option<GameReplayVerdictSlot>,
  /// Context the game's saves are written with.
  save_context: Arc<GameSaveContext>,
  /// Histories of the events taken.
  histories: GameEventHistories,
}

impl GameSimulation {
  /// Starts the loop with `session`'s state at the session's tick.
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
    let static_data: Arc<GameStaticData> = Arc::clone(&state.static_data);

    let game_loop: GameLoop<GameState> = state.start_loop(tick, loop_session)?;

    Ok(Self {
      rules: game_loop.subscribe(GameRulesModelRead),
      game_loop,
      player,
      level,
      levels,
      seed,
      static_data,
      recording,
      replay_verdict,
      save_context,
      histories: GameEventHistories::default(),
    })
  }

  /// Sets the level the loop entered.
  pub(crate) fn set_level(&mut self, name: String) {
    self.level = name;
  }

  /// Takes the verdict of a replay started with `--exit-at-end` once its recording ended. `None` before the end, after
  /// the take, and for any other game.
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

  /// Takes the loop's events since the last call, in order. Logs gameplay events and adds those of A-Life,
  /// damage and effects to their histories, which a load empties.
  ///
  /// This is the only place the events are taken from the loop, so a view plays the returned ones.
  pub(crate) fn take_events(&mut self) -> Vec<LoopEvent<GameEvent>> {
    let events: Vec<LoopEvent<GameEvent>> = self.game_loop.get_events().take();

    for told in &events {
      self.histories.follow_restores(told.restores);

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
            event.config.weapon,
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
            "Bullet of {} at tick {}: {:?} on material {}{target} at {:.2} with power {:.3}",
            hit.source,
            told.tick,
            hit.outcome,
            hit.material,
            hit.point,
            hit.power
          );
        }
        GameEvent::Damage(damage) => {
          let taken: Option<GameDamageTaken> = GameDamageTaken::of(
            damage,
            self.static_data.damage_types.get_names(),
            &self.static_data.body_zones,
            &self.static_data.attributes,
          );

          if let Some(taken) = taken {
            log::debug!("Damage at tick {}: {}", told.tick, taken.describe());
            self.histories.damage.keep(told.tick, taken);
          }
        }
        GameEvent::Search(search) => {
          log::debug!(
            "Creature {} searches {} at tick {}",
            search.owner,
            search.holder,
            told.tick
          );
        }
        GameEvent::Effect(event) => {
          if let Some(change) = GameEffectChange::of(event, &self.static_data.effects) {
            self.histories.effects.keep(told.tick, change);
          }
        }
        GameEvent::Use(used) => log::debug!("Use at tick {}: {used:?}", told.tick),
        GameEvent::Alife(event) => self.histories.alife.keep(told.tick, *event),
        // Steps are heard through sound cues; explosions, sounds and shots are only shown.
        GameEvent::Movement(MoverEvent {
          event: MovementEvent::Step(_),
          ..
        })
        | GameEvent::Explosion(_)
        | GameEvent::Sound(_)
        | GameEvent::Shot(_) => {}
      }
    }

    // Read after the events, so a loaded game that has told nothing yet empties the histories too.
    if let Some(latest) = self.get_latest() {
      self.histories.follow_restores(latest.restores);
    }

    events
  }

  /// Requests the loop to replace its state with save `read`, shown as `name`, between ticks and to continue from the
  /// save's tick.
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
          notes: load.notes,
          proof: load.proof,
          backup_reason,
        },
        heading: state.get_player_heading(),
      })
    })
  }

  /// Sends `command` to the loop.
  ///
  /// # Errors
  ///
  /// Returns an error during a replay or after the loop stopped; the command is dropped.
  pub(crate) fn send(&self, command: GameCommand) -> Result<(), LoopError> {
    self.game_loop.send(command)
  }

  /// Sends `control` to the loop for the player.
  ///
  /// # Errors
  ///
  /// Returns an error during a replay or after the loop stopped; the control is dropped.
  pub fn send_player(&self, control: GameControl) -> Result<(), LoopError> {
    self.send(GameCommand {
      source: GameCommandSource::Player,
      kind: GameCommandKind::Control(GameControlCommand {
        creature: self.player.get_raw(),
        control,
      }),
    })
  }

  /// Returns whether the loop runs, or how it ended.
  pub(crate) fn get_status(&self) -> LoopStatus {
    self.game_loop.get_snapshots().get_status()
  }

  /// Lends the game to a line of the server's commands.
  pub fn lend_console(&self) -> GameServerGame<'_> {
    GameServerGame {
      game_loop: &self.game_loop,
      histories: &self.histories,
      save_context: &self.save_context,
    }
  }

  /// Returns the game loop.
  pub fn get_loop(&self) -> &GameLoop<GameState> {
    &self.game_loop
  }

  /// Returns the latest loop frame; `None` before the first.
  pub fn get_latest(&self) -> Option<Arc<LoopFrame<GameFrame>>> {
    self.game_loop.get_snapshots().get_latest()
  }

  /// Returns the pace of the loop: running, held or stepping.
  pub fn get_pace(&self) -> LoopPace {
    self.game_loop.get_snapshots().get_pace()
  }

  /// Returns the replayed heading of the player; `None` after the replay or without one.
  pub fn get_replayed_heading(&self) -> Option<MovementHeading> {
    if !self.game_loop.is_replaying() {
      return None;
    }

    self.get_latest().map(|frame| frame.state.camera.get_heading())
  }

  /// Returns the creature the player controls.
  pub fn get_player(&self) -> ObjectId {
    self.player
  }

  /// Returns the level name from the load or the last level change.
  pub fn get_level(&self) -> &str {
    &self.level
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

  /// Returns the seed of every random draw.
  pub fn get_seed(&self) -> u64 {
    self.seed
  }

  /// Returns the rules the game is played by; `None` until the loop published them.
  pub fn get_rules(&self) -> Option<GameRules> {
    self.rules.get_latest().map(|latest| latest.model.clone())
  }

  /// Returns the recording the game writes or replays; `None` for a live game.
  pub fn get_recording(&self) -> Option<&GameRecordingRequest> {
    self.recording.as_ref()
  }

  /// Returns the context the game's saves are written with.
  pub(crate) fn get_save_context(&self) -> &Arc<GameSaveContext> {
    &self.save_context
  }

  /// Returns the histories of the game's events since it began or was loaded.
  pub fn get_histories(&self) -> &GameEventHistories {
    &self.histories
  }
}
