//! Links the C++ runtime that `image_dds`'s encoder needs but does not link.
//!
//! `intel_tex_2` ships a prebuilt C++ object that names the runtime's exception personality. MSVC drops the unused
//! object; a Unix linker leaves the symbol undefined.
#![cfg_attr(
  unix,
  expect(unsafe_code, reason = "an empty `extern` block is how source links a system library")
)]

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[link(name = "c++")]
unsafe extern "C" {}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios"))))]
#[link(name = "stdc++")]
unsafe extern "C" {}
