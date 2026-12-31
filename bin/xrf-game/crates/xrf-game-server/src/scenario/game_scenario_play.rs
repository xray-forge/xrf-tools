use std::sync::Arc;
use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_expression::ExpressionRoles;
use xrf_game_loop::{LoopClock, LoopOutcome, LoopSpans, LoopStepper};
use xrf_game_state::{
  GameCommand, GameCommandKind, GameCommandSource, GameState, GameStateDigests, GameWorldCommand, ScenarioCheck,
  ScenarioDefinition,
};

use crate::save::file::game_save_codec::GameSaveCodec;
use crate::scenario::game_scenario_action_error::GameScenarioActionError;
use crate::scenario::game_scenario_mismatch::GameScenarioMismatch;
use crate::scenario::game_scenario_mismatch_cause::GameScenarioMismatchCause;
use crate::scenario::game_scenario_played::GameScenarioPlayed;
use crate::scenario::game_scenario_report::GameScenarioReport;
use crate::session::game_session::GameSession;

/// Game of a scenario, stepped as fast as it goes.
///
/// It has no loop thread, which loads the levels that a game moves to, so the game stays on its first level.
pub(crate) struct GameScenarioPlay {
  scenario: Arc<ScenarioDefinition>,
  /// Objects of the scenario by the names it gives them.
  roles: ExpressionRoles,
  check: ScenarioCheck,
  stepper: LoopStepper<GameState>,
  codec: GameSaveCodec,
}

impl GameScenarioPlay {
  /// Ticks between two comparisons of the plays.
  const COMPARED_EVERY: u32 = 100;

  /// First tick at which the game can be saved, as it places its objects in the tick before.
  const SAVED_AT: u32 = 1;

  /// Creates the play of `scenario` in the new game of `session`, with the scenario's objects as `roles`.
  pub(crate) fn new(scenario: Arc<ScenarioDefinition>, roles: ExpressionRoles, session: GameSession) -> Self {
    Self {
      check: ScenarioCheck::new(Arc::clone(&scenario), roles.clone()),
      scenario,
      roles,
      stepper: LoopStepper::new(Duration::from_secs(1) / LoopClock::DEFAULT_TICK_RATE, session.state),
      codec: GameSaveCodec {
        context: session.save_context,
      },
    }
  }

  /// Plays the game to its end for the expectations, then again from a save of its first tick, and compares the two.
  /// The report of `name` is not judged yet.
  pub(crate) fn run(mut self, name: &str) -> GameScenarioReport {
    let mut report: GameScenarioReport = GameScenarioReport {
      name: String::from(name),
      ..GameScenarioReport::default()
    };

    match self.play(&mut report) {
      Ok(played) => report.mismatch = self.replay(&played),
      Err(error) => report.error = Some(error.to_string()),
    }

    report.expectations = self.check.into_reports();
    report
  }

  /// Plays the game from its start, asking the expectations at each tick, and returns what the second play must repeat.
  ///
  /// # Errors
  ///
  /// Returns the fault of a tick, or the error of a state that does not save.
  pub(crate) fn play(&mut self, report: &mut GameScenarioReport) -> XrfResult<GameScenarioPlayed> {
    let mut played: GameScenarioPlayed = GameScenarioPlayed::default();

    for tick in 1..=self.scenario.ticks {
      report.action_errors.extend(self.step(tick - 1)?);
      report.ticks = tick;

      let state: &GameState = self.stepper.get_state();

      self.check.observe(tick, state);

      if self.is_compared(tick) {
        played
          .digests
          .insert(tick, GameStateDigests::of(u64::from(tick), state));
      }

      if tick == Self::SAVED_AT {
        played.save = self.save(tick)?;
      }
    }

    Ok(played)
  }

  /// Plays the game again from the save of `played`, and returns the first difference.
  pub(crate) fn replay(&mut self, played: &GameScenarioPlayed) -> Option<GameScenarioMismatch> {
    self
      .load(Self::SAVED_AT, &played.save, played)
      .or_else(|| (Self::SAVED_AT + 1..=self.scenario.ticks).find_map(|tick| self.replay_tick(tick, played)))
  }

  /// Steps the second play to `tick`. At a compared one it is compared with the first, then saved, loaded and compared
  /// again, so that a difference tells which of the two made it.
  fn replay_tick(&mut self, tick: u32, played: &GameScenarioPlayed) -> Option<GameScenarioMismatch> {
    if let Err(error) = self.step(tick - 1) {
      return Some(GameScenarioMismatch::broken_off(
        tick,
        GameScenarioMismatchCause::Step,
        &error,
      ));
    }

    if !self.is_compared(tick) {
      return None;
    }

    self
      .compare(tick, GameScenarioMismatchCause::Step, played)
      .or_else(|| match self.save(tick) {
        Ok(save) => self.load(tick, &save, played),
        Err(error) => Some(GameScenarioMismatch::broken_off(
          tick,
          GameScenarioMismatchCause::SaveLoad,
          &error,
        )),
      })
  }

  /// Steps the game from `tick` with the script's actions for it, and returns those it refused.
  fn step(&mut self, tick: u32) -> XrfResult<Vec<GameScenarioActionError>> {
    let Self {
      scenario,
      roles,
      stepper,
      ..
    } = self;
    let actions: Vec<_> = scenario
      .script
      .iter()
      .filter(|(_, step)| step.tick == tick)
      .flat_map(|(name, step)| step.r#do.iter().map(move |action| (name, action)))
      .collect();
    let commands: Vec<GameCommand> = {
      let values = stepper.get_state().get_query_context();

      actions
        .iter()
        .map(|(_, action)| GameCommand {
          source: GameCommandSource::Tools,
          kind: GameCommandKind::World(GameWorldCommand::RunAction(action.create_command(
            action.get_entity().and_then(|entity| entity.find(&values, roles)),
            roles,
          ))),
        })
        .collect()
    };
    let mut asked = actions.iter();
    let mut errors: Vec<GameScenarioActionError> = Vec::new();

    stepper.step_answered(commands, LoopSpans::untimed(), |outcome| {
      if let (Some((step, action)), LoopOutcome::Refused(error)) = (asked.next(), outcome) {
        errors.push(GameScenarioActionError {
          step: String::clone(step),
          tick,
          action: String::from(action.get_text()),
          reason: error.to_string(),
        });
      }
    })?;

    Ok(errors)
  }

  fn save(&self, tick: u32) -> XrfResult<Vec<u8>> {
    self
      .codec
      .encode(u64::from(tick), self.stepper.get_state(), &format!("Tick {tick}"))
  }

  /// Loads `save`, written at `tick`, and compares the game with `played`.
  fn load(&mut self, tick: u32, save: &[u8], played: &GameScenarioPlayed) -> Option<GameScenarioMismatch> {
    let Self { stepper, codec, .. } = self;
    let loaded: XrfResult<()> =
      stepper.restore(u64::from(tick), |state| codec.load_whole(u64::from(tick), state, save));

    match loaded {
      Ok(()) => self.compare(tick, GameScenarioMismatchCause::SaveLoad, played),
      Err(error) => Some(GameScenarioMismatch::broken_off(
        tick,
        GameScenarioMismatchCause::SaveLoad,
        &error,
      )),
    }
  }

  /// Returns how the game differs from `played` at `tick`, a compared one, which `cause` made.
  fn compare(
    &self,
    tick: u32,
    cause: GameScenarioMismatchCause,
    played: &GameScenarioPlayed,
  ) -> Option<GameScenarioMismatch> {
    let first: &GameStateDigests = played.digests.get(&tick)?;
    let second: GameStateDigests = GameStateDigests::of(u64::from(tick), self.stepper.get_state());

    (first.whole != second.whole).then(|| GameScenarioMismatch {
      tick,
      cause,
      fields: first
        .fields
        .find_differences(&second.fields)
        .into_iter()
        .map(String::from)
        .collect(),
      error: None,
    })
  }

  fn is_compared(&self, tick: u32) -> bool {
    tick == Self::SAVED_AT || tick == self.scenario.ticks || tick.is_multiple_of(Self::COMPARED_EVERY)
  }
}
