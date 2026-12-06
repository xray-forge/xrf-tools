//! Links Steam Audio weakly on macOS, so the game starts without it and plays dry. Only links depending on Steam Audio
//! get the flag, since only they carry its search path.

fn main() {
  println!("cargo::rerun-if-changed=build.rs");

  if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
    println!("cargo::rustc-link-arg=-Wl,-weak-lphonon");
  }
}
