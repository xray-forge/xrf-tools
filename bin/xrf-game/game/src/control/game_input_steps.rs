use std::time::{Duration, Instant};

use xrf_game_loop::LoopClock;
use xrf_game_mcp::GameInput;
use xrf_game_platform::{PlatformEventKind, PlatformMouseButton, PlatformPointer, PlatformScancode};

use crate::control::scheduled_input::ScheduledInput;

/// An agent's input steps read into platform events, each due when its waits have passed. The steps' bounds and
/// lengths are the wire's (`GameInput::check`, `GameInput::get_length`), checked as the request was taken, so every
/// step read here is within them.
pub(crate) struct GameInputSteps;

impl GameInputSteps {
  /// One tick of the loop at the rate the game runs it: the loop takes the commands that came since its last tick at
  /// each, so movement reads input no finer than this.
  pub(crate) const TICK: Duration = Duration::from_nanos(1_000_000_000 / LoopClock::DEFAULT_TICK_RATE as u64);

  /// How far apart a turn's motions fall: a tick, the finest the loop takes a `Face` at, so a walk turns by an equal
  /// angle every tick and its path curves rather than bends. The main thread wakes for each, as it does for every
  /// tick, so each motion turns the look in a frame of its own; the view, drawn every 7 to 17 ms, faces a motion or
  /// two newer each frame. Closer motions would turn the view no smoother at 60 frames a second and would reach the
  /// loop two to a tick, where only the later counts.
  pub(crate) const TURN_STEP: Duration = Self::TICK;

  /// The events `inputs` play from `due`, which their waits and drags move on to where the last of them ends, a wait
  /// after the last event included.
  ///
  /// # Errors
  ///
  /// Returns why a step cannot be played, as the bridge shows a failure, the reason alone: a key or button with no such
  /// name.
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

  /// A drag with `button` from `from` to `to` over `length`, from `due`, which it moves on to its release: the pointer
  /// placed at the start, the button pressed a step later, as many moves as `length` holds steps (one at least, never
  /// closer than a step), each carrying its own motion, and the release a step after the last.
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

  /// A turn by `counts`, the mouse's `dx` and `dy`, over `length` from `due`, which it moves on to where the turn ends:
  /// as many motions as `length` holds turn steps (one at least, never closer than a step), the first at `due`, each
  /// its share of the turn, the last what the others left, so the motions sum to the turn asked. None places the
  /// pointer.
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

  /// Adds `kind` to `scheduled`, falling due at `due`.
  fn push(scheduled: &mut Vec<ScheduledInput>, due: Instant, kind: PlatformEventKind) {
    scheduled.push(ScheduledInput { due, kind });
  }

  /// The key SDL names `name`, or why there is none.
  fn read_key(name: &str) -> Result<PlatformScancode, String> {
    PlatformScancode::from_name(name).ok_or_else(|| {
      format!("SDL names no key '{name}'; try `W`, `Grave`, `Return`, `Escape`, `Space`, `Left Shift`, `Up`")
    })
  }

  /// The mouse button `name` names, `left` where none is named, or why there is none.
  fn read_button(name: Option<&str>) -> Result<PlatformMouseButton, String> {
    match name.unwrap_or("left") {
      "left" => Ok(PlatformMouseButton::Left),
      "right" => Ok(PlatformMouseButton::Right),
      "middle" => Ok(PlatformMouseButton::Middle),
      other => Err(format!("no mouse button '{other}'; left, right or middle")),
    }
  }

  /// `scancode` going down or up, no repeat.
  fn create_key(scancode: PlatformScancode, is_down: bool) -> PlatformEventKind {
    PlatformEventKind::Key {
      scancode,
      is_down,
      is_repeat: false,
    }
  }

  /// `button` going down or up at `x`, `y`.
  fn create_button(button: PlatformMouseButton, is_down: bool, x: f32, y: f32) -> PlatformEventKind {
    PlatformEventKind::MouseButton { button, is_down, x, y }
  }
}
