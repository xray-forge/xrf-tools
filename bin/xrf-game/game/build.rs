//! Links Steam Audio's library weakly on macOS, so the game starts without it and plays dry. The flag is given here
//! rather than to every link of the workspace, as the linker must find even a weak library, and only a link depending
//! on Steam Audio carries its search path.

fn main() {
  if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
    println!("cargo::rustc-link-arg=-Wl,-weak-lphonon");
  }
}
