//! Links the C++ runtime that `image_dds`'s encoder needs and does not link: `intel_tex_2` ships its ASTC helper as a
//! prebuilt C++ object, which names the runtime's exception personality. MSVC strips the unused helper; a Unix linker
//! that loads the object leaves the symbol undefined.

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[link(name = "c++")]
unsafe extern "C" {}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios"))))]
#[link(name = "stdc++")]
unsafe extern "C" {}
