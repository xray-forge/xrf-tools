use std::collections::VecDeque;
use std::time::{Duration, Instant};

use serde_json::json;
use xrf_game_mcp::{GameInput, GameResponse};
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};

use crate::control::game_held_button::GameHeldButton;
use crate::control::game_input_steps::GameInputSteps;
use crate::control::scheduled_input::ScheduledInput;
use crate::control::waiting_answer::WaitingAnswer;

/// The input the control endpoint plays into the game, as the window would deliver it, and the requests that played
/// it, answered once their input has run out. It writes nothing itself: answers are taken from it.
///
/// Its contracts:
/// - a request's input starts where the input played before it runs out, its last wait included, or now if later;
/// - a request is answered only once every event it played has been offered to the layers and its last step, a
///   trailing wait included, has run out, and it says when that is due so the main thread wakes for it;
/// - what its played input holds down (keys, buttons) it knows, and a bridge leaving lets all of it go, drops every
///   event not yet delivered and every request not yet answered, so the next bridge starts from nothing held.
#[derive(Debug, Default)]
pub(crate) struct GameControlInput {
  /// Input played and not yet delivered, in the order it falls due.
  inputs: VecDeque<ScheduledInput>,
  /// Requests answered once their last step has run out, in the order they came.
  waiting: VecDeque<WaitingAnswer>,
  /// When input was last delivered up to.
  delivered: Option<Instant>,
  /// When the input played so far runs out, its last wait included; the next request's input starts there.
  scheduled_until: Option<Instant>,
  /// The keys the delivered input holds down.
  keys: Vec<PlatformScancode>,
  /// The mouse buttons the delivered input holds down.
  buttons: Vec<GameHeldButton>,
}

impl GameControlInput {
  /// Plays `inputs` from `now` or once those played before have run out, the request `id` answered once its own have;
  /// or answers why a step cannot be played (`GameInputSteps::read`), the reason alone.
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

  /// Appends to `events`, stamped `at`, the played input fallen due by `now`, knowing what it holds down after.
  pub(crate) fn feed(&mut self, now: Instant, at: Duration, events: &mut Vec<PlatformEvent>) {
    while let Some(input) = self.inputs.pop_front_if(|input| input.due <= now) {
      self.hold(&input.kind);
      events.push(PlatformEvent { at, kind: input.kind });
    }

    self.delivered = Some(now);
  }

  /// The answers of the requests whose input was all delivered and has run out, in the order they came.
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

  /// When the next event falls due or the first waiting request's last step runs out, none while neither waits.
  pub(crate) fn get_due(&self) -> Option<Instant> {
    let input: Option<Instant> = self.inputs.front().map(|input| input.due);
    let answer: Option<Instant> = self.waiting.front().map(|answer| answer.due);

    input.into_iter().chain(answer).min()
  }

  /// Lets go of what the played input holds, from `now`, and forgets everything else a bridge that left played: the
  /// events not yet delivered, and the requests not yet answered, which nobody hears any more.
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

  /// The ids of the requests still unanswered, taken, so each is answered once as play ends.
  pub(crate) fn take_unanswered(&mut self) -> Vec<String> {
    self.waiting.drain(..).map(|answer| answer.id).collect()
  }

  /// Whether the played input holds `scancode` down.
  #[cfg(test)]
  pub(crate) fn is_key_held(&self, scancode: PlatformScancode) -> bool {
    self.keys.contains(&scancode)
  }

  /// Knows what `kind`, delivered, holds down or lets go.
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
