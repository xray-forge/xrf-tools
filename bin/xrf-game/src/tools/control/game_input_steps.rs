use std::time::{Duration, Instant};

use xrf_game_loop::LoopClock;
use xrf_game_platform::{PlatformEventKind, PlatformMouseButton, PlatformPointer, PlatformScancode};
use xrf_game_wire::GameInput;

use crate::tools::control::scheduled_input::ScheduledInput;

/// Converts agent input steps into scheduled platform events. Bounds and lengths are the wire's (`GameInput::check`,
/// `GameInput::get_length`), already checked.
pub(crate) struct GameInputSteps;

impl GameInputSteps {
  /// One loop tick at the default rate; the loop takes commands per tick, so movement input is no finer.
  pub(crate) const TICK: Duration = Duration::from_nanos(1_000_000_000 / LoopClock::DEFAULT_TICK_RATE as u64);

  /// Gap between turn motions: one tick, the finest `Face` rate, so walks curve rather than bend. Each motion lands in
  /// its own frame; closer motions would not look smoother at 60 FPS and would share a tick, where only the later
  /// counts.
  pub(crate) const TURN_STEP: Duration = Self::TICK;

  /// Schedules `inputs` from `due`, advancing it to where the last step ends, trailing wait included.
  ///
  /// # Errors
  ///
  /// Returns the reason alone when a key or button name is unknown.
  pub(crate) fn read(inputs: Vec<GameInput>, due: &mut Instant) -> Result<Vec<ScheduledInput>, String> {
    let mut scheduled: Vec<ScheduledInput> = Vec::new();

    for input in inputs {
      let length: Duration = input.get_length();

      match input {
        GameInput::Press { key } => {
          let scancode: PlatformScancode = Self::read_key(&key)?;
          let up: Instant = *due + length;

          Self::push(&mut scheduled, *due, Self::create_key(scancode, true));
          Self::push(&mut scheduled, up, Self::create_key(scancode, false));
          *due = up;
        }
        GameInput::Down { key } => Self::push(&mut scheduled, *due, Self::create_key(Self::read_key(&key)?, true)),
        GameInput::Up { key } => Self::push(&mut scheduled, *due, Self::create_key(Self::read_key(&key)?, false)),
        GameInput::Text { text } => Self::push(&mut scheduled, *due, PlatformEventKind::Text { text }),
        GameInput::Move { dx, dy, x, y } => {
          // Placed by both coordinates or by neither, as the wire's check holds it.
          let position: Option<PlatformPointer> = x.zip(y).map(|(x, y)| PlatformPointer { x, y });

          Self::push(&mut scheduled, *due, PlatformEventKind::MouseMoved { position, dx, dy });
        }
        GameInput::Turn { dx, dy, .. } => Self::push_turn(&mut scheduled, due, (dx, dy), length),
        GameInput::Click { x, y, button } => {
          let button: PlatformMouseButton = Self::read_button(button.as_deref())?;

          Self::push(&mut scheduled, *due, Self::create_button(button, true, x, y));
          Self::push(&mut scheduled, *due, Self::create_button(button, false, x, y));
        }
        GameInput::MouseDown { x, y, button } => {
          let button: PlatformMouseButton = Self::read_button(button.as_deref())?;

          Self::push(&mut scheduled, *due, Self::create_button(button, true, x, y));
        }
        GameInput::MouseUp { x, y, button } => {
          let button: PlatformMouseButton = Self::read_button(button.as_deref())?;

          Self::push(&mut scheduled, *due, Self::create_button(button, false, x, y));
        }
        GameInput::Drag {
          x,
          y,
          to_x,
          to_y,
          button,
          ms,
        } => {
          let button: PlatformMouseButton = Self::read_button(button.as_deref())?;
          let moving: Duration = ms.map_or(GameInput::DRAG, Duration::from_millis);

          Self::push_drag(
            &mut scheduled,
            due,
            button,
            PlatformPointer { x, y },
            PlatformPointer { x: to_x, y: to_y },
            moving,
          );
        }
        GameInput::Wheel { dy } => Self::push(&mut scheduled, *due, PlatformEventKind::MouseWheel { dx: 0.0, dy }),
        GameInput::Wait { .. } => *due += length,
      }
    }

    Ok(scheduled)
  }

  /// Schedules a `button` drag from `from` to `to` over `length` from `due`, advancing it to the release: place, press
  /// a step later, at least one move per step, release a step after the last.
  fn push_drag(
    scheduled: &mut Vec<ScheduledInput>,
    due: &mut Instant,
    button: PlatformMouseButton,
    from: PlatformPointer,
    to: PlatformPointer,
    length: Duration,
  ) {
    let moves: u32 = u32::try_from(length.as_millis() / GameInput::DRAG_STEP.as_millis())
      .unwrap_or(u32::MAX)
      .max(1);
    let interval: Duration = (length / moves).max(GameInput::DRAG_STEP);
    let mut at: Instant = *due;
    let mut last: PlatformPointer = from;

    Self::push(
      scheduled,
      at,
      PlatformEventKind::MouseMoved {
        position: Some(from),
        dx: 0.0,
        dy: 0.0,
      },
    );
    at += GameInput::DRAG_STEP;
    Self::push(scheduled, at, Self::create_button(button, true, from.x, from.y));

    for index in 1..=moves {
      let share: f32 = index as f32 / moves as f32;
      let position: PlatformPointer = PlatformPointer {
        x: from.x + (to.x - from.x) * share,
        y: from.y + (to.y - from.y) * share,
      };

      at += interval;
      Self::push(
        scheduled,
        at,
        PlatformEventKind::MouseMoved {
          position: Some(position),
          dx: position.x - last.x,
          dy: position.y - last.y,
        },
      );
      last = position;
    }

    at += GameInput::DRAG_STEP;
    Self::push(scheduled, at, Self::create_button(button, false, to.x, to.y));
    *due = at;
  }

  /// Schedules a turn by `counts` over `length` from `due`, advancing it to the end: one motion per turn step from
  /// `due`, the last taking the remainder so they sum exactly. No motion places the pointer.
  fn push_turn(scheduled: &mut Vec<ScheduledInput>, due: &mut Instant, counts: (f32, f32), length: Duration) {
    let motions: u32 = u32::try_from(length.as_millis() / Self::TURN_STEP.as_millis())
      .unwrap_or(u32::MAX)
      .max(1);
    let interval: Duration = length / motions;
    let mut at: Instant = *due;
    let mut turned: (f32, f32) = (0.0, 0.0);

    for index in 1..=motions {
      // The last takes the rest, so the motions sum to the whole exactly: what the others turned is none of it or
      // within a factor of two of it, where a difference of two floats is exact.
      let reached: (f32, f32) = if index == motions {
        counts
      } else {
        let share: f32 = index as f32 / motions as f32;

        (counts.0 * share, counts.1 * share)
      };
      let motion: (f32, f32) = (reached.0 - turned.0, reached.1 - turned.1);

      Self::push(
        scheduled,
        at,
        PlatformEventKind::MouseMoved {
          position: None,
          dx: motion.0,
          dy: motion.1,
        },
      );
      turned = (turned.0 + motion.0, turned.1 + motion.1);
      at += interval;
    }

    *due += length;
  }

  /// Schedules `kind` at `due`.
  fn push(scheduled: &mut Vec<ScheduledInput>, due: Instant, kind: PlatformEventKind) {
    scheduled.push(ScheduledInput { due, kind });
  }

  /// Parses SDL key `name`, or returns why not.
  fn read_key(name: &str) -> Result<PlatformScancode, String> {
    PlatformScancode::from_name(name).ok_or_else(|| {
      format!("SDL names no key '{name}'; try `W`, `Grave`, `Return`, `Escape`, `Space`, `Left Shift`, `Up`")
    })
  }

  /// Parses mouse button `name`, `left` by default, or returns why not.
  fn read_button(name: Option<&str>) -> Result<PlatformMouseButton, String> {
    match name.unwrap_or("left") {
      "left" => Ok(PlatformMouseButton::Left),
      "right" => Ok(PlatformMouseButton::Right),
      "middle" => Ok(PlatformMouseButton::Middle),
      other => Err(format!("no mouse button '{other}'; left, right or middle")),
    }
  }

  /// Creates a non-repeating key event for `scancode`.
  fn create_key(scancode: PlatformScancode, is_down: bool) -> PlatformEventKind {
    PlatformEventKind::Key {
      scancode,
      is_down,
      is_repeat: false,
    }
  }

  /// Creates a `button` event at `x`, `y`.
  fn create_button(button: PlatformMouseButton, is_down: bool, x: f32, y: f32) -> PlatformEventKind {
    PlatformEventKind::MouseButton { button, is_down, x, y }
  }
}
