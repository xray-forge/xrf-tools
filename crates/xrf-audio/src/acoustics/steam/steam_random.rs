#![cfg_attr(
  unix,
  expect(unsafe_code, reason = "seeds the C runtime's generator Steam Audio draws from")
)]

/// The C runtime's `rand()`, which Steam Audio never seeds and draws a reverb's delay lines from as it makes one: what
/// drew from it before decides which lines the reverb gets. At 48 kHz one of them is 841 or 24389 samples long by the
/// number drawn.
pub(crate) struct SteamRandom;

impl SteamRandom {
  /// Runs `make` with the generator at one same place each time. The process shares one generator, so it is seeded
  /// anew, and makers take turns, as two at once would split its numbers between them.
  ///
  /// # Errors
  ///
  /// Returns the error of `make`.
  #[cfg(unix)]
  pub(crate) fn restart_for<T: Send>(make: impl Fn() -> Result<T, String> + Send) -> Result<T, String> {
    use std::ffi::c_uint;
    use std::sync::{Mutex, MutexGuard, PoisonError};

    unsafe extern "C" {
      fn srand(seed: c_uint);
    }

    static TURN: Mutex<()> = Mutex::new(());

    let _turn: MutexGuard<'_, ()> = TURN.lock().unwrap_or_else(PoisonError::into_inner);

    // SAFETY: `srand` takes any seed and touches the generator's state alone.
    unsafe { srand(1) };

    make()
  }

  /// Runs `make` with the generator at one same place each time. Each thread here has a generator of its own, starting
  /// alike, so `make` runs on a new thread: the library may hold its own copy of the C runtime, whose generator nothing
  /// else can seed.
  ///
  /// # Errors
  ///
  /// Returns the error of `make`, or why the thread does not start.
  #[cfg(windows)]
  pub(crate) fn restart_for<T: Send>(make: impl Fn() -> Result<T, String> + Send) -> Result<T, String> {
    use std::panic::resume_unwind;
    use std::thread;

    thread::scope(|scope| {
      thread::Builder::new()
        .name(String::from("xrf-audio-reverb"))
        .spawn_scoped(scope, move || {
          // A new thread's first numbers give a 48 kHz reverb the short line; the second ones give it the long line,
          // which the other systems' seed gives.
          drop(make());
          make()
        })
        .map_err(|error| format!("The thread making it does not start: {error}"))?
        .join()
        .unwrap_or_else(|panic| resume_unwind(panic))
    })
  }
}
