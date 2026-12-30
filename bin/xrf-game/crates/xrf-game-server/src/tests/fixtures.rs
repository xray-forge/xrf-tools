//! Test fixtures of the server: a console over a test game without a window, parts that show each load,
//! and a player under effects.

use std::time::{Duration, Instant};

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_attributes::{AttributeName, ModifierOperation};
use xrf_game_console::{ConsoleAnswer, ConsoleCompletion, ConsoleRegistry, ConsoleReply};
use xrf_game_effects::{
  AttributeModifierDefinition, EffectClock, EffectDefinition, EffectDefinitions, EffectDuration, EffectStacking,
};
use xrf_game_loop::{LoopSession, LoopStepper};
use xrf_game_objects::ObjectCreature;
use xrf_game_state::fixtures::fixture_states::{STEP, player_id, state, static_data_mut, world_command};
use xrf_game_state::{
  GameAttributeCommand, GameCommand, GameDefinitions, GameEffectCommand, GamePauseReason, GameState, GameWorldCommand,
};
use xrf_job::parallel::ThreadPool;
use xrf_logging::{LogFilter, LogLevels};

use crate::console::game_server_commands::GameServerCommands;
use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::fixtures::fixture_server::{GameServerFixture, WAIT};
use crate::flow::game_server::GameServer;
use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::load::game_load_parts::GameLoadParts;

/// Parts that show the level and read nothing, so a load stays held until released.
pub(crate) struct ShownParts;

impl GameLoadParts for ShownParts {
  const HAS_VIEW: bool = true;

  type Host = ();
  type Picture = ();
  type Start = ();
  type Level = ();

  fn read_host(_: &GameFileSystem, _: &GameConfigs, _: &GameDefinitions) -> XrfResult<Self::Host> {
    Ok(())
  }

  fn read_picture(_: &GameFileSystem, _: &str, _: u64) -> Option<Self::Picture> {
    None
  }

  fn read_start(_: &GameHost) -> XrfResult<Self::Start> {
    Ok(())
  }

  fn read_level(_: &Self::Host, _: &GameFileSystem, _: &GameLevel, _: &ThreadPool) -> Self::Level {}
}

/// Waits until the loop of `server` is held for a level change, or released, as `is_held` says.
pub(crate) fn wait_load_pause<P: GameLoadParts>(server: &GameServer<P>, is_held: bool) {
  let deadline: Instant = Instant::now() + WAIT;

  while server
    .get_simulation()
    .expect("a game runs")
    .get_pace()
    .is_held_by(GamePauseReason::LOAD)
    != is_held
  {
    assert!(
      Instant::now() < deadline,
      "the loop's pace never followed the level change"
    );
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// Server console over a test game without a window. The default has no game and no log level rules.
pub(crate) struct ServerConsole {
  /// Registry of the server's commands.
  pub(crate) registry: ConsoleRegistry<GameServerFamily>,
  /// Server each line runs on.
  pub(crate) server: GameServerFixture,
  /// Log levels each line changes.
  pub(crate) log_levels: LogLevels,
  /// Effects requested by the lines since the last take, in order.
  pub(crate) effects: Vec<GameServerEffect>,
}

impl Default for ServerConsole {
  fn default() -> Self {
    Self::over_server(GameServerFixture::default())
  }
}

impl ServerConsole {
  /// Creates the console over the test field, with a loop in `session`.
  pub(crate) fn running(session: LoopSession<GameState>) -> Self {
    Self::over_server(GameServerFixture::running(session))
  }

  /// Creates the console over `state`, with a loop in a default session.
  pub(crate) fn over(state: GameState) -> Self {
    Self::over_server(GameServerFixture::over(state, LoopSession::default()))
  }

  /// Creates the console without a game, with its saves in the directory `name` (`saves_directory`).
  pub(crate) fn with_saves(name: &str) -> Self {
    Self::over_server(GameServerFixture::default().with_saves(name))
  }

  /// Creates the console over `server`.
  fn over_server(server: GameServerFixture) -> Self {
    Self {
      registry: GameServerCommands::create(),
      server,
      log_levels: LogLevels::new(LogFilter::without_directives()),
      effects: Vec::new(),
    }
  }

  /// Runs `line` and returns its reply.
  pub(crate) fn ask(&mut self, line: &str) -> ConsoleReply {
    let Self {
      registry,
      server,
      log_levels,
      effects,
    } = self;

    registry.execute(&mut server.lend(log_levels, effects), line)
  }

  /// Runs `line`, which must answer at once.
  pub(crate) fn run(&mut self, line: &str) -> ConsoleAnswer {
    match self.ask(line) {
      ConsoleReply::Now(answer) => answer,
      ConsoleReply::Later(_) => panic!("'{line}' answered later"),
    }
  }

  /// Completes `line` as Tab does in the console.
  pub(crate) fn complete(&mut self, line: &str) -> ConsoleCompletion {
    let Self {
      registry,
      server,
      log_levels,
      effects,
    } = self;

    registry.complete(&server.lend(log_levels, effects), line)
  }

  /// Takes the effects requested since the last take, in order.
  pub(crate) fn take_effects(&mut self) -> Vec<GameServerEffect> {
    std::mem::take(&mut self.effects)
  }
}

fn create_effect(duration: EffectDuration, attribute: &str, operation: ModifierOperation) -> EffectDefinition {
  EffectDefinition {
    duration,
    changes: Vec::new(),
    modifiers: vec![AttributeModifierDefinition {
      attribute: AttributeName::new(attribute),
      operation,
      magnitude: 0.5,
    }],
    clock: EffectClock::Simulation,
    stacking: EffectStacking::default(),
  }
}

/// Makes the player of `game` a living creature online, and gives the game the effects `load`, for 2 s, and `hunger`,
/// a lasting one.
pub(crate) fn define_effects(game: &mut GameState) {
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });
  game.world.objects.bring_online(player_id(), 0);

  let definitions: EffectDefinitions = EffectDefinitions::new(
    BTreeMap::from([
      (
        String::from("load"),
        create_effect(
          EffectDuration::HasDuration(Duration::from_secs(2)),
          "carry_weight",
          ModifierOperation::Add,
        ),
      ),
      (
        String::from("hunger"),
        create_effect(EffectDuration::Infinite, "satiety", ModifierOperation::Multiply),
      ),
    ]),
    &game.static_data.attributes,
  );

  static_data_mut(game).effects = definitions;
}

/// Creates the command that puts `effect` on the player.
pub(crate) fn apply_effect(effect: &str) -> GameCommand {
  world_command(GameWorldCommand::ChangeEffects(GameEffectCommand::Apply {
    creature: player_id().get_raw(),
    effect: String::from(effect),
  }))
}

/// The player of [`define_effects`], with a satiety of 0.8, after the tick that put both effects on it.
pub(crate) fn affected() -> LoopStepper<GameState> {
  let mut game: GameState = state();

  define_effects(&mut game);

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);

  stepper
    .step([
      world_command(GameWorldCommand::SetAttribute(GameAttributeCommand {
        creature: player_id().get_raw(),
        attribute: String::from("satiety"),
        value: 0.8,
      })),
      apply_effect("load"),
      apply_effect("hunger"),
    ])
    .expect("a step");

  stepper
}
