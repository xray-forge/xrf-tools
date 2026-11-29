use std::time::{Duration, Instant};

use xrf_game_mcp::GameInput;
use xrf_game_platform::{PlatformEventKind, PlatformMouseButton, PlatformScancode};

use crate::control::scheduled_input::ScheduledInput;

/// An agent's input steps read into platform events, each due when its waits have passed.
pub(crate) struct GameInputSteps;

impl GameInputSteps {
  /// The longest a request's waits may run: under the bridge's wait for its answer.
  pub(crate) const LONGEST: Duration = Duration::from_secs(20);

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
  /// name, a move placing the pointer by one coordinate, or waits longer than `LONGEST`.
  pub(crate) fn read(inputs: Vec<GameInput>, due: &mut Instant) -> Result<Vec<ScheduledInput>, String> {
    let start: Instant = *due;
    let mut scheduled: Vec<ScheduledInput> = Vec::new();

    for input in inputs {
      match input {
        GameInput::Press { key } => {
          let scancode: PlatformScancode = Self::read_key(&key)?;

          Self::push(&mut scheduled, *due, Self::create_key(scancode, true));
          Self::push(&mut scheduled, *due, Self::create_key(scancode, false));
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
