//! Stepper that checks a test's game while it plays: the same commands must give the same game again, and also when it
//! is saved and loaded every tick.

use std::fmt::Debug;
use std::ops::Deref;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSpans, LoopState, LoopStepper};

use crate::fixtures::fixture_states::{STEP, load_body, save_body};
use crate::phase::game_channels::GameChannels;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_command::GameCommand;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

/// Way a [`SyncTestShadow`] plays beside the test's game.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SyncTestMode {
  /// The same as the test's game, which finds differences between runs: hash map order, a clock, a seed.
  Repeated,
  /// Saved and loaded in place with fresh caches before every tick, as in a new process. This finds state a save leaves
  /// out or a cache keeps.
  Reloaded,
  /// With each tick's commands in the opposite order, so every pair is tried both ways.
  Reversed,
}

/// Events of one tick and the refusals of its commands.
#[derive(Debug, PartialEq)]
struct SyncTestTick {
  events: Vec<GameEvent>,
  refusals: Vec<GameError>,
}

impl SyncTestTick {
  /// Steps `stepper` one tick with `commands`.
  fn step(stepper: &mut LoopStepper<GameState>, commands: Vec<GameCommand>) -> Self {
    let mut refusals: Vec<GameError> = Vec::new();
    let events: Vec<GameEvent> = stepper
      .step_answered(commands, LoopSpans::untimed(), |outcome| {
        if let LoopOutcome::Refused(error) = outcome {
          refusals.push(error);
        }
      })
      .expect("a step");

    Self { events, refusals }
  }
}

/// Second game stepped beside the test's, which must stay equal to it.
struct SyncTestShadow {
  mode: SyncTestMode,
  stepper: LoopStepper<GameState>,
}

impl SyncTestShadow {
  fn step(&mut self, mut commands: Vec<GameCommand>) -> SyncTestTick {
    match self.mode {
      SyncTestMode::Repeated => {}
      SyncTestMode::Reloaded => self.reload(),
      SyncTestMode::Reversed => commands.reverse(),
    }

    SyncTestTick::step(&mut self.stepper, commands)
  }

  fn reload(&mut self) {
    let tick: u64 = self.stepper.get_time().tick;

    self
      .stepper
      .restore(tick, |state| {
        let body: Vec<u8> = save_body(state)?;

        state.caches.clear();
        load_body(state, &body)
      })
      .expect("loaded");
  }

  /// Asserts that the shadow has the `digest` of `played`; a failure names the tick and the fields that differ.
  fn assert_met(&self, played: &LoopStepper<GameState>, digest: GameStateDigest) {
    let tick: u64 = played.get_time().tick;

    if GameStateDigest::of(tick, self.stepper.get_state()) == digest {
      return;
    }

    let (played, shadow): (GameStateDigests, GameStateDigests) = (
      GameStateDigests::of(tick, played.get_state()),
      GameStateDigests::of(tick, self.stepper.get_state()),
    );

    panic!(
      "the {:?} game parts from the test's at tick {tick}, in fields {}",
      self.mode,
      played.fields.find_differences(&shadow.fields).join(", ")
    );
  }
}

/// Steps a test's game like [`LoopStepper`], with shadow games stepped by the same commands, after GGPO's sync test.
///
/// Every tick, each shadow must reach the same digest and give the same events. Reads go to the test's own game; tests
/// step and change it only through this type, so no shadow misses anything.
pub struct SyncTestStepper {
  played: LoopStepper<GameState>,
  shadows: Vec<SyncTestShadow>,
}

impl SyncTestStepper {
  /// Creates the stepper of the game `create` makes, once for the test and once per shadow, each at tick 0. Changes
  /// `create` made to objects are passed on first, as before any save.
  pub fn new(create: impl Fn() -> GameState) -> Self {
    Self::new_with(|| (create(), ())).0
  }

  /// Creates the stepper as [`Self::new`] does and also returns what `create` returns beside its game, such as the ids
  /// it made.
  pub fn new_with<T: Debug + PartialEq>(create: impl Fn() -> (GameState, T)) -> (Self, T) {
    Self::with_modes(create, &[SyncTestMode::Repeated, SyncTestMode::Reloaded])
  }

  /// Creates the stepper of a game a save cannot keep whole, such as one with script functions on its objects. Its one
  /// shadow is never saved.
  pub fn new_unsaved<T: Debug + PartialEq>(create: impl Fn() -> (GameState, T)) -> (Self, T) {
    Self::with_modes(create, &[SyncTestMode::Repeated])
  }

  /// Creates the stepper as [`Self::new_with`] does and also checks that the order of a tick's commands changes
  /// nothing. Use it when each command is for another creature.
  pub fn new_in_any_order<T: Debug + PartialEq>(create: impl Fn() -> (GameState, T)) -> (Self, T) {
    Self::with_modes(
      create,
      &[SyncTestMode::Repeated, SyncTestMode::Reloaded, SyncTestMode::Reversed],
    )
  }

  fn with_modes<T: Debug + PartialEq>(create: impl Fn() -> (GameState, T), modes: &[SyncTestMode]) -> (Self, T) {
    let create = || {
      let (mut state, made): (GameState, T) = create();

      state.apply_deferred();

      (state, made)
    };
    let (played, made): (GameState, T) = create();
    let shadows: Vec<SyncTestShadow> = modes
      .iter()
      .map(|mode| {
        let (shadow, again): (GameState, T) = create();

        assert_eq!(again, made, "what the {mode:?} game was created with");

        SyncTestShadow {
          mode: *mode,
          stepper: LoopStepper::new(STEP, shadow),
        }
      })
      .collect();

    (
      Self {
        played: LoopStepper::new(STEP, played),
        shadows,
      },
      made,
    )
  }

  /// Steps one tick with `commands` and returns its events.
  ///
  /// # Panics
  ///
  /// Panics when the game refuses a command or faults, when a channel is not empty after the tick, or when a shadow
  /// differs. Also panics on a level change, because a level is built for one game.
  pub fn step(&mut self, commands: impl IntoIterator<Item = GameCommand>) -> Vec<GameEvent> {
    let tick: u64 = self.played.get_time().tick;
    let SyncTestTick { events, refusals } = self.step_all(commands.into_iter().collect());

    assert!(refusals.is_empty(), "commands of tick {tick} are refused: {refusals:?}");

    events
  }

  /// Steps one tick with `command`, which the game must refuse, and returns the reason.
  ///
  /// # Panics
  ///
  /// Panics when the game takes `command`, or as [`Self::step`] does.
  pub fn step_refused(&mut self, command: GameCommand) -> GameError {
    let tick: u64 = self.played.get_time().tick;

    self
      .step_all(vec![command])
      .refusals
      .pop()
      .unwrap_or_else(|| panic!("the command of tick {tick} is taken"))
  }

  fn step_all(&mut self, commands: Vec<GameCommand>) -> SyncTestTick {
    let tick: u64 = self.played.get_time().tick;
    let played: SyncTestTick = SyncTestTick::step(&mut self.played, Self::copy(&commands));
    let digest: GameStateDigest = GameStateDigest::of(self.played.get_time().tick, self.played.get_state());

    let channels: &GameChannels = &self.played.get_state().channels;

    assert!(
      channels.is_empty() && channels.ended_effects.is_empty(),
      "a channel holds something after tick {tick}"
    );

    for shadow in &mut self.shadows {
      let stepped: SyncTestTick = shadow.step(Self::copy(&commands));

      shadow.assert_met(&self.played, digest);
      assert_eq!(stepped, played, "what the {:?} game told at tick {tick}", shadow.mode);
    }

    played
  }

  fn copy(commands: &[GameCommand]) -> Vec<GameCommand> {
    commands
      .iter()
      .map(|command| {
        command
          .borrow_level()
          .try_map_level(|_| Err("a level is built for one game"))
          .expect("a command every game takes")
      })
      .collect()
  }

  /// Steps `count` ticks with `commands` at the first, and returns all their events.
  ///
  /// # Panics
  ///
  /// Panics as [`Self::step`] does.
  pub fn run(&mut self, commands: impl IntoIterator<Item = GameCommand>, count: u64) -> Vec<GameEvent> {
    let mut commands: Vec<GameCommand> = commands.into_iter().collect();

    (0..count)
      .flat_map(|_| self.step(std::mem::take(&mut commands)))
      .collect()
  }

  /// Changes the state between two ticks, which nothing in play does. `change` gets each game and its tick, and its
  /// changes to objects are passed on.
  pub fn edit(&mut self, change: impl Fn(&mut GameState, u64)) {
    let tick: u64 = self.played.get_time().tick;

    self.restore(tick, |state| {
      change(state, tick);
      state.apply_deferred();

      Ok(())
    });
  }

  /// Writes the body of a save of the test's game.
  pub fn save(&self) -> Vec<u8> {
    save_body(self.played.get_state()).expect("a save")
  }

  /// Loads the save `body`, made at `tick`, into every game, as a load between two ticks does.
  ///
  /// # Panics
  ///
  /// Panics when the save does not load whole.
  pub fn load(&mut self, tick: u64, body: &[u8]) {
    self.restore(tick, |state| load_body(state, body));
  }

  fn restore(&mut self, tick: u64, load: impl Fn(&mut GameState) -> XrfResult<()>) {
    self.played.restore(tick, &load).expect("loaded");

    for shadow in &mut self.shadows {
      shadow.stepper.restore(tick, &load).expect("loaded");
    }
  }
}

impl Deref for SyncTestStepper {
  type Target = LoopStepper<GameState>;

  fn deref(&self) -> &Self::Target {
    &self.played
  }
}
