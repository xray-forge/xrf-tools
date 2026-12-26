//! A stepper that checks a test's game as the test plays it: the same commands play the same game again, and one saved
//! and loaded every tick.

use std::fmt::Debug;
use std::ops::Deref;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSpans, LoopState, LoopStepper};

use crate::fixtures::fixture_states::{STEP, load_body, save_body};
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_command::GameCommand;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

/// How a [`SyncTestShadow`] plays beside the test's game.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SyncTestMode {
  /// As the test's game does, which finds what differs from run to run: a hash map's order, a clock, a seed.
  Repeated,
  /// Saved and loaded back in place into fresh caches before every tick, as a load in a new process is, which finds
  /// state a save leaves out and state a cache keeps.
  Reloaded,
  /// Taking each tick's commands in the opposite order, so every two of a tick meet both ways round.
  Reversed,
}

/// What one tick told and which of its commands the game refused.
#[derive(Debug, PartialEq)]
struct SyncTestTick {
  events: Vec<GameEvent>,
  refusals: Vec<GameError>,
}

impl SyncTestTick {
  /// Steps `stepper` one tick taking `commands`.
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

/// A second game stepped beside the test's, which must not part from it.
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

  /// Checks that the shadow stands where `played` does, whose digest is `digest`, naming the tick and the fields it
  /// parts in where it does not.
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

/// Steps a test's game as [`LoopStepper`] does, with shadows of it stepped beside it by the same commands, after GGPO's
/// sync test: each tick every shadow must reach the same digest and tell the same events. Reads go to the test's own
/// game, which a test steps and changes through this type alone, so no shadow misses anything.
pub struct SyncTestStepper {
  played: LoopStepper<GameState>,
  shadows: Vec<SyncTestShadow>,
}

impl SyncTestStepper {
  /// Creates the stepper of the game `create` makes, once for the test and once a shadow, each at tick 0, what
  /// `create` did to objects handed on, as it is before any save.
  pub fn new(create: impl Fn() -> GameState) -> Self {
    Self::new_with(|| (create(), ())).0
  }

  /// Creates the stepper as [`Self::new`] does, with what `create` answers beside its game, the ids of what it made.
  pub fn new_with<T: Debug + PartialEq>(create: impl Fn() -> (GameState, T)) -> (Self, T) {
    Self::with_modes(create, &[SyncTestMode::Repeated, SyncTestMode::Reloaded])
  }

  /// Creates the stepper of a game no save keeps whole, such as one with functions scripts set on its objects: its one
  /// shadow is never saved.
  pub fn new_unsaved<T: Debug + PartialEq>(create: impl Fn() -> (GameState, T)) -> (Self, T) {
    Self::with_modes(create, &[SyncTestMode::Repeated])
  }

  /// Creates the stepper as [`Self::new_with`] does, also checking that the order of a tick's commands changes nothing,
  /// as it must not where each is another creature's.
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

  /// Steps one tick taking `commands`, answering what the tick told.
  ///
  /// # Panics
  ///
  /// Panics when the game refuses a command or faults, when a channel holds something after the tick, when a shadow
  /// parts from the game, or on a level change, whose level is built for one game.
  pub fn step(&mut self, commands: impl IntoIterator<Item = GameCommand>) -> Vec<GameEvent> {
    let tick: u64 = self.played.get_time().tick;
    let SyncTestTick { events, refusals } = self.step_all(commands.into_iter().collect());

    assert!(refusals.is_empty(), "commands of tick {tick} are refused: {refusals:?}");

    events
  }

  /// Steps one tick taking `command`, which the game must refuse, answering why it did.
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

    assert!(
      self.played.get_state().channels.is_empty(),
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

  /// Steps `count` ticks taking `commands` at the first, answering everything they told.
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

  /// Changes the state between two ticks as nothing in play does, handing `change` each game and the tick it stands at,
  /// what it does to objects handed on.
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

  /// Puts the save `body`, made at `tick`, in place of every game's state, as a load between two ticks does.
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
