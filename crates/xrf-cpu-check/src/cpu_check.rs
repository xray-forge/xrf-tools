use std::ffi::CStr;
use std::io::{self, Write};
use std::process::ExitCode;

/// Startup check that the processor supports the instructions the build is compiled for.
pub struct CpuCheck;

impl CpuCheck {
  /// Why the program cannot start. Terminated and in ASCII, so the error box takes it without converting it.
  const REASON: &CStr = c"This computer's processor is too old. The program needs AVX2 and FMA, which most processors \
                          made since 2015 have.";

  /// Prints to standard error that `program` cannot start on this processor and returns the failure code to exit with,
  /// or returns `None` when the processor is supported.
  #[inline(never)]
  pub fn report_to_console(program: &str) -> Option<ExitCode> {
    if Self::is_supported() {
      return None;
    }

    drop(writeln!(
      io::stderr(),
      "{program} cannot start. {}",
      Self::REASON.to_str().unwrap_or_default()
    ));

    Some(ExitCode::FAILURE)
  }

  /// Reports as [`Self::report_to_console`] does and, on Windows, also shows an error box for programs without a
  /// console. `program` is the box's title, in ASCII.
  ///
  /// This crate is itself built for a newer processor, so even copying a string may compile to instructions this one
  /// lacks. The box is therefore called here with text that needs no conversion, not through a shared helper.
  #[inline(never)]
  pub fn report_to_dialog(program: &CStr) -> Option<ExitCode> {
    let failure: ExitCode = Self::report_to_console(program.to_str().unwrap_or_default())?;

    #[cfg(windows)]
    Self::show_dialog(program);

    Some(failure)
  }

  /// Shows the error box and ends the process when the processor is not supported. [`crate::check_before_main`] has it
  /// called before the static initialisers of linked C++ libraries, which may hold code this processor lacks.
  ///
  /// The C runtime and `std` are not ready that early, so it only makes system calls.
  #[cfg(windows)]
  #[inline(never)]
  pub fn stop_before_main(program: &CStr) {
    use windows::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};

    if Self::is_supported() {
      return;
    }

    Self::show_dialog(program);

    #[expect(unsafe_code, reason = "Win32's process calls have no safe binding")]
    // SAFETY: the handle names this process, whose `main` has not started, so no work is lost.
    drop(unsafe { TerminateProcess(GetCurrentProcess(), 1) });
  }

  #[cfg(windows)]
  fn show_dialog(program: &CStr) {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxA};
    use windows::core::PCSTR;

    #[expect(unsafe_code, reason = "Win32's message box has no safe binding")]
    // SAFETY: both strings are terminated and outlive the call, and it names no owner window.
    unsafe {
      MessageBoxA(
        None,
        PCSTR(Self::REASON.as_ptr().cast()),
        PCSTR(program.as_ptr().cast()),
        MB_OK | MB_ICONERROR,
      )
    };
  }

  /// Queries `cpuid` directly, because `is_x86_feature_detected!` always returns true for features the build enables.
  #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
  fn is_supported() -> bool {
    use std::arch::x86_64::{__cpuid, _xgetbv};

    /// Extended features leaf, with the AVX2 bit in its `ebx`.
    const EXTENDED_LEAF: u32 = 7;
    const AVX2: u32 = 1 << 5;
    /// Bits of leaf 1's `ecx`: fused multiply-add, and whether the system reports the registers it saves.
    const FMA: u32 = 1 << 12;
    const OSXSAVE: u32 = 1 << 27;
    /// `XCR0` bits for both halves of the wide registers. The system may leave them off on a processor with AVX2, which
    /// makes every instruction on them illegal.
    const WIDE_REGISTERS: u64 = 0b110;

    let is_capable: bool = __cpuid(0).eax >= EXTENDED_LEAF
      && __cpuid(1).ecx & (FMA | OSXSAVE) == FMA | OSXSAVE
      && __cpuid(EXTENDED_LEAF).ebx & AVX2 != 0;

    if !is_capable {
      return false;
    }

    #[expect(unsafe_code, reason = "the instruction is illegal where the system does not answer")]
    // SAFETY: `OSXSAVE` is set, so the system allows `xgetbv`.
    let kept: u64 = unsafe { _xgetbv(0) };

    kept & WIDE_REGISTERS == WIDE_REGISTERS
  }

  #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
  fn is_supported() -> bool {
    true
  }
}

#[cfg(test)]
mod tests {
  use super::CpuCheck;

  #[test]
  fn lets_a_program_start_on_the_processor_its_tests_run_on() {
    assert!(CpuCheck::report_to_console("a test").is_none());
  }
}
