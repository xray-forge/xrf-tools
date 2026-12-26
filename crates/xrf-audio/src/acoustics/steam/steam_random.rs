#![cfg_attr(
  unix,
  expect(unsafe_code, reason = "seeds the C runtime's generator Steam Audio draws from")
)]

/// The C runtime's `rand()`, which Steam Audio draws a new reverb's delay lines from and never seeds.
///
/// Earlier draws therefore change the reverb: at 48 kHz one line is 841 or 24389 samples long depending on the number
/// drawn.
pub(crate) struct SteamRandom;

impl SteamRandom {
  /// Runs `make` with the generator in the same state each time.
  ///
  /// The process shares one generator, so it is seeded again, and callers take turns so none splits another's numbers.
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

  /// Runs `make` with the generator in the same state each time.
  ///
  /// Each thread has its own generator with the same start, so `make` runs on a new thread. Seeding would not be
  /// enough: the library may hold its own copy of the C runtime, whose generator nothing else can seed.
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
          // A new thread's first numbers give a 48 kHz reverb the short line. The second ones give the long line, as
          // seeding does on other systems.
          drop(make());
          make()
        })
        .map_err(|error| format!("The thread making it does not start: {error}"))?
        .join()
        .unwrap_or_else(|panic| resume_unwind(panic))
    })
  }
}
