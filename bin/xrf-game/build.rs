//! Links Steam Audio weakly on macOS, so the game starts without it and plays dry. Only links depending on Steam Audio
//! get the flag, since only they carry its search path. Embeds the application icon on Windows. Stages the native
//! libraries the game loads from its install's `bin/` into `target/<profile>/bin/`, so a development build finds them
//! where a packaged one does.

use std::fs;
use std::path::{Path, PathBuf};

fn main() {
  println!("cargo::rerun-if-changed=build.rs");

  if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
    println!("cargo::rustc-link-arg=-Wl,-weak-lphonon");
  }

  stage_libraries();

  // Gives the executable the application mark in Explorer, shortcuts and the window. `compile` reports `NotWindows` and
  // does nothing when the target is not Windows, so it needs no cfg of its own.
  println!("cargo::rerun-if-changed=xrf-game.rc");
  println!("cargo::rerun-if-changed=icons");

  embed_resource::compile("xrf-game.rc", embed_resource::NONE)
    .manifest_required()
    .expect("failed to embed the windows resource");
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

      fs::create_dir_all(&binaries).expect("the profile's libraries folder is made");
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

/// Copies `source` over `target` unless it already holds the same bytes, so a running game keeps its loaded copy.
fn copy_changed(source: &Path, target: &Path) {
  let is_same: bool = fs::read(target).is_ok_and(|held| fs::read(source).is_ok_and(|read| read == held));

  if !is_same {
    fs::copy(source, target)
      .unwrap_or_else(|error| panic!("{} is not staged at {}: {error}", source.display(), target.display()));
  }
}

fn env(name: &str) -> String {
  std::env::var(name).unwrap_or_else(|_| panic!("cargo sets {name} for a build script"))
}
