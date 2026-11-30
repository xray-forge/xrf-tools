use std::time::{Duration, Instant};

use xrf_game_loop::LoopClock;
use xrf_game_mcp::GameInput;
use xrf_game_platform::{PlatformEventKind, PlatformMouseButton, PlatformScancode};

use crate::control::scheduled_input::ScheduledInput;

/// An agent's input steps read into platform events, each due when its waits have passed.
pub(crate) struct GameInputSteps;

impl GameInputSteps {
  /// The longest a request's waits may run: under the bridge's wait for its answer.
  pub(crate) const LONGEST: Duration = Duration::from_secs(20);

  /// One tick of the loop at the rate the game runs it: the loop takes the commands that came since its last tick at
  /// each, so movement reads input no finer than this.
  pub(crate) const TICK: Duration = Duration::from_nanos(1_000_000_000 / LoopClock::DEFAULT_TICK_RATE as u64);

  /// How long a press holds its key: four ticks, so a tick falls between its down and its up however each is
  /// delivered. Either may reach the loop up to a main-thread frame late (about 8 ms at 130 frames a second), and a
  /// tick that runs long (a recording's digest, up to about 25 ms) takes every command come meanwhile at once; four
  /// ticks outlast both, and a press of a movement key still moves the actor only a few centimetres.
  pub(crate) const PRESS: Duration = Self::TICK.saturating_mul(4);

  /// How long a turn takes unless told.
  pub(crate) const TURN: Duration = Duration::from_millis(300);

  /// How far apart a turn's motions fall: a tick, the finest the loop takes a `Face` at, so a walk turns by an equal
  /// angle every tick and its path curves rather than bends. The main thread wakes for each, as it does for every
  /// tick, so each motion turns the look in a frame of its own; the view, drawn every 7 to 17 ms, faces a motion or
  /// two newer each frame. Closer motions would turn the view no smoother at 60 frames a second and would reach the
  /// loop two to a tick, where only the later counts.
  pub(crate) const TURN_STEP: Duration = Self::TICK;

  /// How long a drag takes unless told.
  pub(crate) const DRAG: Duration = Duration::from_millis(300);

  /// How far apart a drag's events fall: past the developer layer's quickest build after input (8 ms) with room to
  /// spare, so each lands in a build of its own, where egui takes a press, its moves and its release in one build as no
  /// drag at all.
  pub(crate) const DRAG_STEP: Duration = Duration::from_millis(25);

  /// The events `inputs` play from `due`, which their waits and drags move on to where the last of them ends, a wait
  /// after the last event included.
  ///
  /// # Errors
  ///
  /// Returns why a step cannot be played, as the bridge shows a failure, the reason alone: a key or button with no such
  /// name, a count or place out of bounds (`GameInput::check`), a move placing the pointer by one coordinate, or
  /// waits, presses, turns and drags longer than `LONGEST`.
  pub(crate) fn read(inputs: Vec<GameInput>, due: &mut Instant) -> Result<Vec<ScheduledInput>, String> {
    let start: Instant = *due;
    let mut scheduled: Vec<ScheduledInput> = Vec::new();

    for input in inputs {
      if let Some(reason) = input.check() {
        return Err(reason);
      }

      match input {
        GameInput::Press { key } => {
          let scancode: PlatformScancode = Self::read_key(&key)?;
          let up: Instant = Self::check_longest(start, *due, Self::PRESS)?;

          Self::push(&mut scheduled, *due, Self::create_key(scancode, true));
          Self::push(&mut scheduled, up, Self::create_key(scancode, false));
          *due = up;
        }
        GameInput::Down { key } => Self::push(&mut scheduled, *due, Self::create_key(Self::read_key(&key)?, true)),
        GameInput::Up { key } => Self::push(&mut scheduled, *due, Self::create_key(Self::read_key(&key)?, false)),
        GameInput::Text { text } => Self::push(&mut scheduled, *due, PlatformEventKind::Text { text }),
        GameInput::Move { dx, dy, x, y } => {
          let position: Option<(f32, f32)> = match (x, y) {
            (Some(x), Some(y)) => Some((x, y)),
            (None, None) => None,
            _ => return Err(String::from("a move places the pointer by both x and y, or by neither")),
          };

          Self::push(&mut scheduled, *due, PlatformEventKind::MouseMoved { position, dx, dy });
        }
        GameInput::Turn { dx, dy, ms } => {
          let length: Duration = ms.map_or(Self::TURN, Duration::from_millis);

          // Refused before it is laid out: a turn is as many motions as its length holds ticks.
          Self::check_longest(start, *due, length)?;
          Self::push_turn(&mut scheduled, due, (dx, dy), length);
        }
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
          let length: Duration = ms.map_or(Self::DRAG, Duration::from_millis);

          // Refused before it is laid out: a drag is as many events as its length holds steps.
          Self::check_longest(start, *due, length)?;
          Self::push_drag(&mut scheduled, due, button, (x, y), (to_x, to_y), length);
          Self::check_longest(start, *due, Duration::ZERO)?;
        }
        GameInput::Wheel { dy } => Self::push(&mut scheduled, *due, PlatformEventKind::MouseWheel { dx: 0.0, dy }),
        GameInput::Wait { ms } => {
          *due = Self::check_longest(start, *due, Duration::from_millis(ms))?;
        }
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
    from: (f32, f32),
    to: (f32, f32),
    length: Duration,
  ) {
    let moves: u32 = u32::try_from(length.as_millis() / Self::DRAG_STEP.as_millis())
      .unwrap_or(u32::MAX)
      .max(1);
    let interval: Duration = (length / moves).max(Self::DRAG_STEP);
    let mut at: Instant = *due;
    let mut last: (f32, f32) = from;

    Self::push(
      scheduled,
      at,
      PlatformEventKind::MouseMoved {
        position: Some(from),
        dx: 0.0,
        dy: 0.0,
      },
    );
    at += Self::DRAG_STEP;
    Self::push(scheduled, at, Self::create_button(button, true, from.0, from.1));

    for index in 1..=moves {
      let share: f32 = index as f32 / moves as f32;
      let position: (f32, f32) = (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share);

      at += interval;
      Self::push(
        scheduled,
        at,
        PlatformEventKind::MouseMoved {
          position: Some(position),
          dx: position.0 - last.0,
          dy: position.1 - last.1,
        },
      );
      last = position;
    }

    at += Self::DRAG_STEP;
    Self::push(scheduled, at, Self::create_button(button, false, to.0, to.1));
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

  fn push(scheduled: &mut Vec<ScheduledInput>, due: Instant, kind: PlatformEventKind) {
    scheduled.push(ScheduledInput { due, kind });
  }

  /// Where steps running `length` on from `due` end, refused where that is past `LONGEST` from `start`: a length no
  /// instant can hold is refused as any other too long, never added.
  fn check_longest(start: Instant, due: Instant, length: Duration) -> Result<Instant, String> {
    due
      .checked_add(length)
      .filter(|end| end.duration_since(start) <= Self::LONGEST)
      .ok_or_else(|| format!("the waits run past {} s", Self::LONGEST.as_secs()))
  }

  fn read_key(name: &str) -> Result<PlatformScancode, String> {
    PlatformScancode::from_name(name).ok_or_else(|| {
      format!("SDL names no key '{name}'; try `W`, `Grave`, `Return`, `Escape`, `Space`, `Left Shift`, `Up`")
    })
  }

  fn read_button(name: Option<&str>) -> Result<PlatformMouseButton, String> {
    match name.unwrap_or("left") {
      "left" => Ok(PlatformMouseButton::Left),
      "right" => Ok(PlatformMouseButton::Right),
      "middle" => Ok(PlatformMouseButton::Middle),
      other => Err(format!("no mouse button '{other}'; left, right or middle")),
    }
  }

  fn create_key(scancode: PlatformScancode, is_down: bool) -> PlatformEventKind {
    PlatformEventKind::Key {
      scancode,
      is_down,
      is_repeat: false,
    }
  }

  fn create_button(button: PlatformMouseButton, is_down: bool, x: f32, y: f32) -> PlatformEventKind {
    PlatformEventKind::MouseButton { button, is_down, x, y }
  }
}
