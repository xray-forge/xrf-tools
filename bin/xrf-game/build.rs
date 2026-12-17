//! Links Steam Audio so the game starts without it on Windows and macOS, playing dry, and finds it in `bin/` on Linux.
//! Embeds the application icon on Windows. Stages the native libraries the game loads from its install's `bin/` into
//! `target/<profile>/bin/`, so a development build finds them where a packaged one does. Records the build, which a
//! save names its game by.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use xrf_build_info::BuildInfoEmitter;

fn main() {
  BuildInfoEmitter::emit(&["."]);

  keep_delay_loads();
  link_steam_audio();
  stage_libraries();

  // Gives the executable the application mark in Explorer, shortcuts and the window. `compile` reports `NotWindows` and
  // does nothing when the target is not Windows, so it needs no cfg of its own.
  embed_resource::compile("xrf-game.rc", embed_resource::NONE)
    .manifest_required()
    .expect("failed to embed the windows resource");
}

/// Adds whichever delay-loads of `.cargo/config.toml` the game needs and the build flags lack, so it starts without
/// Steam Audio and loads SDL by its path: Cargo drops that table's flags whenever `RUSTFLAGS` is set.
fn keep_delay_loads() {
  const DELAY_LOADS: [&str; 2] = ["phonon.dll", "SDL3.dll"];

  if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
    return;
  }

  let flags: String = std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
  let missing: Vec<&str> = DELAY_LOADS
    .into_iter()
    .filter(|library| !flags.contains(&format!("/DELAYLOAD:{library}")))
    .collect();

  if missing.is_empty() {
    return;
  }

  for library in missing {
    println!("cargo::rustc-link-arg-bins=/DELAYLOAD:{library}");
  }

  if !flags.contains("delayimp.lib") {
    println!("cargo::rustc-link-arg-bins=delayimp.lib");
  }
}

/// Links Steam Audio weakly on macOS, so the game starts without it: only links depending on it get the flag, since
/// only they carry its search path. On Linux the game looks for it in the `bin/` beside its executable, where it is
/// staged and installed, and does not start without it.
fn link_steam_audio() {
  match std::env::var("CARGO_CFG_TARGET_OS").as_deref() {
    Ok("macos") => println!("cargo::rustc-link-arg=-Wl,-weak-lphonon"),
    Ok("linux") => println!("cargo::rustc-link-arg-bins=-Wl,-rpath,$ORIGIN/bin"),
    _ => {}
  }
}

/// Copies each library `cargo make fetch-sdks` placed in `.sdks/` into the profile's `bin/`. A library not fetched is
/// skipped: the game then names it when it fails to load, or plays without it.
fn stage_libraries() {
  let sdks: PathBuf = PathBuf::from(env("CARGO_MANIFEST_DIR")).join("../../.sdks");
  // `OUT_DIR` lies under `target/<profile>/build/`, as `<package>-<hash>/out` or, in Cargo's newer layout,
  // `<package>/<hash>/out`.
  let out: PathBuf = PathBuf::from(env("OUT_DIR"));
  let binaries: PathBuf = out
    .ancestors()
    .find(|directory| directory.file_name().is_some_and(|name| name == "build"))
    .and_then(Path::parent)
    .expect("the build directory lies in a profile directory")
    .join("bin");

  for library in list_libraries() {
    let source: PathBuf = sdks.join(library);

    println!("cargo::rerun-if-changed={}", source.display());

    if source.is_file() {
      let target: PathBuf = binaries.join(source.file_name().expect("a library has a file name"));

      // A staged library deleted or never copied (a profile directory emptied by hand, a copy refused while a running
      // game held it) runs the script again.
      println!("cargo::rerun-if-changed={}", target.display());

      fs::create_dir_all(&binaries).expect("the profile's libraries directory is made");
      copy_changed(&source, &target);
    }
  }
}

/// The libraries the game loads on the target, each relative to `.sdks/`.
fn list_libraries() -> Vec<&'static str> {
  match std::env::var("CARGO_CFG_TARGET_OS").as_deref() {
    Ok("windows") => {
      let mut libraries: Vec<&'static str> = vec!["sdl3/SDL3.dll", "dxc/dxcompiler.dll", "steam-audio/phonon.dll"];

      if std::env::var_os("CARGO_FEATURE_DLSS").is_some() {
        libraries.push("dlss/lib/Windows_x86_64/rel/nvngx_dlss.dll");
        libraries.push("dlss/lib/Windows_x86_64/rel/nvngx_dlssd.dll");
      }

      libraries
    }
    Ok("macos") => vec!["steam-audio/libphonon.dylib"],
    _ => vec!["steam-audio/libphonon.so"],
  }
}

/// Copies `source` over `target` unless it already holds the same bytes, so a running game keeps its loaded copy. The
/// target takes the source's modification time: Cargo reruns a script whose watched file is newer than its last run, so
/// a copy stamped during the run would rerun it on every build.
fn copy_changed(source: &Path, target: &Path) {
  let is_same: bool = fs::read(target).is_ok_and(|held| fs::read(source).is_ok_and(|read| read == held));

  if !is_same {
    fs::copy(source, target)
      .unwrap_or_else(|error| panic!("{} is not staged at {}: {error}", source.display(), target.display()));
  }

  let source_modified: Option<SystemTime> = fs::metadata(source).and_then(|metadata| metadata.modified()).ok();
  let target_modified: Option<SystemTime> = fs::metadata(target).and_then(|metadata| metadata.modified()).ok();

  if let Some(modified) = source_modified
    && source_modified != target_modified
  {
    // A library a running game holds refuses the write; the script then only runs again next build.
    let _ = File::options()
      .write(true)
      .open(target)
      .and_then(|file| file.set_modified(modified));
  }
}

fn env(name: &str) -> String {
  std::env::var(name).unwrap_or_else(|_| panic!("cargo sets {name} for a build script"))
}
