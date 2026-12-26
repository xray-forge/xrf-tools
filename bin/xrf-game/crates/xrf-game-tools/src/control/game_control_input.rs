use std::time::{Duration, Instant};

use serde_json::json;
use xrf_collections::VecDeque;
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};
use xrf_game_wire::{GameInput, GameResponse};

use crate::control::game_held_button::GameHeldButton;
use crate::control::game_input_steps::GameInputSteps;
use crate::control::scheduled_input::ScheduledInput;
use crate::control::waiting_answer::WaitingAnswer;

/// Control endpoint input, played as window events, and the requests waiting for it to end.
///
/// A request's input starts now or after earlier input ends. The request is answered once all its events are delivered
/// and its last step, trailing wait included, ends. When the bridge leaves, held keys and buttons are released, and
/// undelivered events and unanswered requests are dropped.
#[derive(Debug, Default)]
pub(crate) struct GameControlInput {
  /// Undelivered input, in due order.
  inputs: VecDeque<ScheduledInput>,
  /// Requests awaiting the end of their last step, in arrival order.
  waiting: VecDeque<WaitingAnswer>,
  /// Time up to which input was last delivered.
  delivered: Option<Instant>,
  /// End of scheduled input, last wait included, where the next request starts.
  scheduled_until: Option<Instant>,
  /// Keys held by delivered input.
  keys: Vec<PlatformScancode>,
  /// Mouse buttons held by delivered input.
  buttons: Vec<GameHeldButton>,
}

impl GameControlInput {
  /// Schedules `inputs` from `now` or after earlier input, to answer `id` when they end.
  ///
  /// # Errors
  ///
  /// Returns the reason when a step cannot be played (`GameInputSteps::read`).
  pub(crate) fn schedule(&mut self, id: String, inputs: Vec<GameInput>, now: Instant) -> Result<(), String> {
    let mut due: Instant = self.scheduled_until.map_or(now, |until| until.max(now));
    let scheduled: Vec<ScheduledInput> = GameInputSteps::read(inputs, &mut due)?;

    self.scheduled_until = Some(due);
    self.waiting.push_back(WaitingAnswer {
      id,
      due,
      events: scheduled.len(),
    });
    self.inputs.extend(scheduled);

    Ok(())
  }

  /// Appends input due by `now` to `events`, stamped `at`, and tracks the keys and buttons it holds.
  pub(crate) fn feed(&mut self, now: Instant, at: Duration, events: &mut Vec<PlatformEvent>) {
    while let Some(input) = self.inputs.pop_front_if(|input| input.due <= now) {
      self.hold(&input.kind);
      events.push(PlatformEvent { at, kind: input.kind });
    }

    self.delivered = Some(now);
  }

  /// Takes the answers of requests whose input has ended, in arrival order.
  pub(crate) fn take_answered(&mut self) -> Vec<GameResponse> {
    let Some(delivered) = self.delivered else {
      return Vec::new();
    };
    let mut answered: Vec<GameResponse> = Vec::new();

    while let Some(answer) = self.waiting.pop_front_if(|answer| answer.due <= delivered) {
      answered.push(GameResponse::succeed(&answer.id, json!({ "delivered": answer.events })));
    }

    answered
  }

  /// Returns when the next event or request end is due, or `None` when neither is pending.
  pub(crate) fn get_due(&self) -> Option<Instant> {
    let input: Option<Instant> = self.inputs.front().map(|input| input.due);
    let answer: Option<Instant> = self.waiting.front().map(|answer| answer.due);

    input.into_iter().chain(answer).min()
  }

  /// Releases held input at `now` and drops undelivered events and unanswered requests, after the bridge left.
  pub(crate) fn leave(&mut self, now: Instant) {
    let keys = self.keys.drain(..).map(|scancode| PlatformEventKind::Key {
      scancode,
      is_down: false,
      is_repeat: false,
    });
    let buttons = self.buttons.drain(..).map(|held| PlatformEventKind::MouseButton {
      button: held.button,
      is_down: false,
      x: held.x,
      y: held.y,
    });
    let releases: VecDeque<ScheduledInput> = keys
      .chain(buttons)
      .map(|kind| ScheduledInput { due: now, kind })
      .collect();

    self.inputs = releases;
    self.waiting.clear();
    self.scheduled_until = None;
  }

  /// Takes the ids of unanswered requests, to fail each once when play ends.
  pub(crate) fn take_unanswered(&mut self) -> Vec<String> {
    self.waiting.drain(..).map(|answer| answer.id).collect()
  }

  /// Returns whether played input holds `scancode`.
  #[cfg(test)]
  pub(crate) fn is_key_held(&self, scancode: PlatformScancode) -> bool {
    self.keys.contains(&scancode)
  }

  /// Tracks the key or button that delivered `kind` holds or releases.
  fn hold(&mut self, kind: &PlatformEventKind) {
    match kind {
      PlatformEventKind::Key {
        scancode,
        is_down: true,
        ..
      } if !self.keys.contains(scancode) => self.keys.push(*scancode),
      PlatformEventKind::Key {
        scancode,
        is_down: false,
        ..
      } => self.keys.retain(|held| held != scancode),
      PlatformEventKind::MouseButton {
        button,
        is_down: true,
        x,
        y,
      } if !self.buttons.iter().any(|held| held.button == *button) => self.buttons.push(GameHeldButton {
        button: *button,
        x: *x,
        y: *y,
      }),
      PlatformEventKind::MouseButton {
        button, is_down: false, ..
      } => self.buttons.retain(|held| held.button != *button),
      _ => {}
    }
  }
}
