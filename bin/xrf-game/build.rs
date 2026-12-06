//! Links Steam Audio weakly on macOS, so the game starts without it and plays dry. Only links depending on Steam Audio
//! get the flag, since only they carry its search path. Embeds the application icon on Windows.

fn main() {
  println!("cargo::rerun-if-changed=build.rs");

  if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
    println!("cargo::rustc-link-arg=-Wl,-weak-lphonon");
  }

  // Gives the executable the application mark in Explorer, shortcuts and the window. `compile` reports `NotWindows` and
  // does nothing when the target is not Windows, so it needs no cfg of its own.
  println!("cargo::rerun-if-changed=xrf-game.rc");
  println!("cargo::rerun-if-changed=icons");

  embed_resource::compile("xrf-game.rc", embed_resource::NONE)
    .manifest_required()
    .expect("failed to embed the windows resource");
}
