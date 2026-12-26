//! Adds `SDL3_LIB_DIR` to the linker search path on Windows, where `sdl3-sys` finds no SDL through pkg-config or vcpkg.
//!
//! `.cargo/config.toml` sets it to the copy `cargo make fetch-sdks` downloads. Elsewhere pkg-config finds the system's
//! SDL.

fn main() {
  println!("cargo::rerun-if-env-changed=SDL3_LIB_DIR");

  if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
    return;
  }

  if let Ok(directory) = std::env::var("SDL3_LIB_DIR") {
    println!("cargo::rustc-link-search=native={directory}");
  }
}
