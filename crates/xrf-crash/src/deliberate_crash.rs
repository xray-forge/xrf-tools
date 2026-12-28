#![expect(unsafe_code, reason = "breaks the process as native code would")]

use std::hint;
use std::process;
use std::ptr;

use serde::{Deserialize, Serialize};

/// Way to crash the calling process on purpose.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliberateCrash {
  /// Rust panic.
  Panic,
  /// Write to an address no process owns.
  Memory,
  /// Abort of the C runtime, as a failed assertion of a C++ library.
  Abort,
  /// Recursion without an end.
  StackOverflow,
}

unsafe extern "C" {
  safe fn abort() -> !;
}

impl DeliberateCrash {
  /// Every way, in the order they are listed.
  pub const ALL: [Self; 4] = [Self::Panic, Self::Memory, Self::Abort, Self::StackOverflow];

  /// Address of the write, in the first page, which every system leaves unmapped.
  const UNMAPPED: usize = 8;

  /// Crashes the process, or aborts it where the system lets the crash pass.
  ///
  /// # Panics
  ///
  /// Panics for [`Self::Panic`].
  pub fn crash(self) -> ! {
    match self {
      Self::Panic => panic!("asked to panic"),
      // SAFETY: not sound by intent; the write faults, which ends the process.
      Self::Memory => unsafe { ptr::without_provenance_mut::<u8>(Self::UNMAPPED).write_volatile(1) },
      Self::Abort => abort(),
      Self::StackOverflow => {
        hint::black_box(Self::recurse(0));
      }
    }

    process::abort()
  }

  #[expect(unconditional_recursion, reason = "overflows the stack")]
  #[inline(never)]
  fn recurse(depth: u64) -> u64 {
    let frame: [u64; 128] = hint::black_box([depth; 128]);

    Self::recurse(depth + 1) + hint::black_box(frame)[0]
  }
}
