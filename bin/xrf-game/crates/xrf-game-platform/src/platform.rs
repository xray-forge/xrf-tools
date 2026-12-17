use std::time::Duration;

use sdl3::event::Event;
use sdl3::gamepad::Gamepad;
use sdl3::video::Window;
use sdl3::{EventPump, EventSubsystem, GamepadSubsystem, Sdl, VideoSubsystem};
use xrf_collections::HashMap;

use crate::clipboard::platform_clipboard::PlatformClipboard;
use crate::clipboard::platform_sdl_clipboard::PlatformSdlClipboard;
use crate::event::platform_event::PlatformEvent;
use crate::platform_library::PlatformLibrary;
use crate::platform_waker::PlatformWaker;
use crate::window::platform_display::PlatformDisplay;
use crate::window::platform_window::PlatformWindow;
use crate::window::platform_window_command::PlatformWindowCommand;
use crate::window::platform_window_mode::PlatformWindowMode;
use crate::window::platform_window_request::PlatformWindowRequest;

/// Game platform: SDL started with its window and events on the thread that started it, which SDL treats as the main
/// thread. It is the only entry to SDL, so the library loads before any call.
pub struct Platform {
  context: Sdl,
  /// Where its window opens.
  display: PlatformDisplay,
  video: VideoSubsystem,
  gamepads: GamepadSubsystem,
  pump: EventPump,
  /// SDL event subsystem, kept so other threads' wakes have a queue.
  events: EventSubsystem,
  /// Opened gamepads by event id; unopened pads send no events.
  opened: HashMap<u32, Gamepad>,
  /// Waker other threads use to end the event wait, once attached.
  waker: Option<PlatformWaker>,
}

impl Drop for Platform {
  fn drop(&mut self) {
    // SDL closes with the platform: a thread still running wakes nothing from here.
    if let Some(waker) = &self.waker {
      waker.detach();
    }
  }
}

impl Platform {
  /// Longest SDL wait in milliseconds; SDL reads negative waits as endless.
  const LONGEST_WAIT: u32 = i32::MAX as u32;

  /// SDL's video driver that reaches no desktop, built into every SDL: its windows are sized, focused and sent events
  /// as any, and shown nowhere.
  const OFFSCREEN_DRIVER: &'static str = "dummy";

  /// Starts SDL with video and gamepads, its window to open on `display`.
  ///
  /// # Errors
  ///
  /// Returns why SDL cannot start: a missing or broken library, or a failing subsystem.
  pub fn start(display: PlatformDisplay) -> Result<Self, String> {
    PlatformLibrary::load()?;

    // Past the environment's own choice, which names how this desktop is reached.
    if display == PlatformDisplay::Offscreen
      && !sdl3::hint::set_with_priority(
        sdl3::hint::names::VIDEO_DRIVER,
        Self::OFFSCREEN_DRIVER,
        &sdl3::hint::Hint::Override,
      )
    {
      return Err(String::from("SDL does not take the driver of an offscreen window"));
    }

    let context: Sdl = sdl3::init().map_err(|error| format!("SDL cannot start: {error}"))?;
    let video: VideoSubsystem = context
      .video()
      .map_err(|error| format!("SDL's video cannot start: {error}"))?;
    let gamepads: GamepadSubsystem = context
      .gamepad()
      .map_err(|error| format!("SDL's gamepads cannot start: {error}"))?;
    let pump: EventPump = context
      .event_pump()
      .map_err(|error| format!("SDL's events cannot be read: {error}"))?;
    let events: EventSubsystem = context
      .event()
      .map_err(|error| format!("SDL's events cannot be reached: {error}"))?;

    log::info!(
      "SDL {} started, video on {}",
      sdl3::version::version(),
      video.current_video_driver()
    );

    Ok(Self {
      context,
      display,
      video,
      gamepads,
      pump,
      events,
      opened: HashMap::new(),
      waker: None,
    })
  }

  /// Shows `message` under `title` in an error dialog and waits until the user closes it. It needs no started platform:
  /// SDL's library loads here when nothing loaded it yet, so it also tells of a run that ended before its window.
  ///
  /// # Errors
  ///
  /// Returns why the dialog cannot show: a missing library, or SDL refusing the dialog.
  pub fn show_error(title: &str, message: &str) -> Result<(), String> {
    PlatformLibrary::load()?;

    // SDL refuses text holding a NUL, as the clipboard does.
    sdl3::messagebox::show_simple_message_box(
      sdl3::messagebox::MessageBoxFlag::ERROR,
      &title.replace('\0', ""),
      &message.replace('\0', ""),
      None::<&Window>,
    )
    .map_err(|error| format!("SDL's error dialog cannot show: {error}"))
  }

  /// Attaches `waker` so other threads can end event waits; a wake requested earlier ends the next wait at once.
  pub fn attach(&mut self, waker: PlatformWaker) {
    waker.attach(&self.events);
    self.waker = Some(waker);
  }

  /// Opens the game window, offscreen or centred on the main display, hidden until `PlatformWindowCommand::Show`, since
  /// the renderer's first frame takes seconds.
  ///
  /// # Errors
  ///
  /// Returns why SDL cannot open it or apply the requested mode.
  pub fn open_window(&self, request: &PlatformWindowRequest) -> Result<PlatformWindow, String> {
    let window: Window = self
      .video
      .window(&request.title, request.size.width, request.size.height)
      .resizable()
      .high_pixel_density()
      .position_centered()
      .hidden()
      .build()
      .map_err(|error| format!("The window cannot be opened: {error}"))?;
    let clipboard: PlatformClipboard =
      PlatformClipboard::new(Box::new(PlatformSdlClipboard::new(self.video.clipboard())));
    let mut window: PlatformWindow =
      PlatformWindow::new(window, self.context.mouse(), self.video.text_input(), clipboard);

    if self.display == PlatformDisplay::Offscreen {
      window = window.with_offscreen();
    }

    if request.mode != PlatformWindowMode::Windowed {
      window.apply(PlatformWindowCommand::SetMode { mode: request.mode })?;
    }

    Ok(window)
  }

  /// Returns whole milliseconds for SDL to wait at least `timeout`. SDL waits one millisecond short after checking its
  /// queue, so rounding is adjusted to avoid spinning.
  pub(crate) fn get_wait_milliseconds(timeout: Duration) -> u32 {
    if timeout.is_zero() {
      return 0;
    }

    u32::try_from(timeout.as_nanos().div_ceil(1_000_000))
      .unwrap_or(Self::LONGEST_WAIT)
      .saturating_add(1)
      .min(Self::LONGEST_WAIT)
  }

  /// Returns the event clock time since SDL started, to the millisecond.
  pub fn get_time(&self) -> Duration {
    Duration::from_millis(sdl3::timer::ticks())
  }

  /// Waits up to `timeout` in whole milliseconds, then appends all waiting events to `events`, oldest first, opening
  /// gamepads as they connect. Waiting or arriving events and wakes (`PlatformWaker`, which appends nothing) end the
  /// wait early; a zero timeout only polls.
  pub fn wait(&mut self, timeout: Duration, events: &mut Vec<PlatformEvent>) {
    let first: Option<Event> = self.pump.wait_event_timeout_ms(Self::get_wait_milliseconds(timeout));

    for event in first.into_iter().chain(self.pump.poll_iter()) {
      match &event {
        // A wake's event, the only user event pushed: settled as it is taken and never before, since one pushed
        // while this pass still reads the queue is taken by it too, and a waker told too early that nothing waits
        // would skip every wake after it.
        Event::User { .. } => {
          if let Some(waker) = &self.waker {
            waker.settle();
          }
        }
        Event::GamepadAdded { which, .. } => match self.gamepads.open(*which) {
          Ok(gamepad) => {
            log::info!("Gamepad {which} connected: {}", gamepad.name().unwrap_or_default());
            self.opened.insert(which.raw(), gamepad);
          }
          Err(error) => log::warn!("Gamepad {which} cannot be opened: {error}"),
        },
        Event::GamepadRemoved { which, .. } => {
          self.opened.remove(&which.raw());
        }
        _ => {}
      }

      events.extend(PlatformEvent::read(event));
    }
  }
}
