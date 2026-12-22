use std::io::{self, Write};
use std::process::ExitCode;

/// Whether the processor runs what the build is compiled for, asked before anything else of a program runs.
pub struct CpuCheck;

impl CpuCheck {
  /// Says on standard error that `program` cannot start on this processor and answers the failure to end with; none
  /// where it can.
  #[inline(never)]
  pub fn report_to_console(program: &str) -> Option<ExitCode> {
    if Self::is_supported() {
      return None;
    }

    drop(writeln!(io::stderr(), "{}", Self::format_message(program)));

    Some(ExitCode::FAILURE)
  }

  /// [`Self::report_to_console`], and in an error box on Windows, where a program started without a console has nowhere
  /// else to say it.
  #[inline(never)]
  pub fn report_to_dialog(program: &str) -> Option<ExitCode> {
    let failure: ExitCode = Self::report_to_console(program)?;

    #[cfg(windows)]
    {
      use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
      use windows::core::HSTRING;

      #[expect(unsafe_code, reason = "Win32's message box has no safe binding")]
      // SAFETY: both strings outlive the call, and it names no owner window.
      unsafe {
        MessageBoxW(
          None,
          &HSTRING::from(Self::format_message(program)),
          &HSTRING::from(program),
          MB_OK | MB_ICONERROR,
        )
      };
    }

    Some(failure)
  }

  fn format_message(program: &str) -> String {
    format!(
      "{program} cannot start: this computer's processor is too old. It needs AVX2 and FMA, which most processors made \
       since 2015 have."
    )
  }

  /// Asks the processor itself: `is_x86_feature_detected!` answers yes to whatever the build is compiled for.
  #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
  fn is_supported() -> bool {
    use std::arch::x86_64::{__cpuid, _xgetbv};

    /// The leaf of the extended features, and AVX2's bit in its `ebx`.
    const EXTENDED_LEAF: u32 = 7;
    const AVX2: u32 = 1 << 5;
    /// The bits of leaf 1's `ecx`: fused multiply-add, and the system answering which registers it keeps.
    const FMA: u32 = 1 << 12;
    const OSXSAVE: u32 = 1 << 27;
    /// The bits of its answer (`XCR0`) for both halves of the wide registers, which a system may leave off on a
    /// processor with AVX2: every instruction on them is then illegal.
    const WIDE_REGISTERS: u64 = 0b110;

    let is_capable: bool = __cpuid(0).eax >= EXTENDED_LEAF
      && __cpuid(1).ecx & (FMA | OSXSAVE) == FMA | OSXSAVE
      && __cpuid(EXTENDED_LEAF).ebx & AVX2 != 0;

    if !is_capable {
      return false;
    }

    #[expect(unsafe_code, reason = "the instruction is illegal where the system does not answer")]
    // SAFETY: `OSXSAVE` is set, which says the system answers.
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
