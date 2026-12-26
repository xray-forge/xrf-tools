use std::process::ExitCode;

/// Report of a failed start, before any window is open.
pub(crate) struct ApplicationFailure;

impl ApplicationFailure {
  /// Logs why the application cannot start and returns the failure code of the process.
  ///
  /// A release build on Windows has no console, so it also shows the message in a message box.
  pub(crate) fn report(message: &str) -> ExitCode {
    log::error!("{message}");

    #[cfg(all(windows, not(debug_assertions)))]
    {
      use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
      use windows::core::HSTRING;

      #[expect(unsafe_code, reason = "Win32's message box has no safe binding")]
      // SAFETY: both strings outlive the call, and it names no owner window.
      unsafe {
        MessageBoxW(
          None,
          &HSTRING::from(message),
          &HSTRING::from("The application cannot start"),
          MB_OK | MB_ICONERROR,
        )
      };
    }

    ExitCode::FAILURE
  }
}
