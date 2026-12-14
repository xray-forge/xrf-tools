//! Under the `steam-audio` feature, stages Steam Audio's library in this build's `OUT_DIR` and names that directory as a
//! native search path. Cargo puts a build script's search paths inside its target directory on the dynamic library path
//! of every binary it runs, so a test or `cargo run` linking Steam Audio finds it wherever Cargo lays its binaries out,
//! and no path is written into a binary. Windows delay-loads the library and loads it by its path, so stages nothing.

use std::env;
use std::fs::{self, File, Metadata};
use std::path::{Path, PathBuf};

fn main() {
  println!("cargo::rerun-if-changed=build.rs");
  println!("cargo::rerun-if-env-changed=STEAMAUDIO_LIB_DIR");

  if env::var_os("CARGO_FEATURE_STEAM_AUDIO").is_none() {
    return;
  }

  let library: &str = match env::var("CARGO_CFG_TARGET_OS").as_deref() {
    Ok("windows") => return,
    Ok("macos") => "libphonon.dylib",
    _ => "libphonon.so",
  };

  // Without the directory `audionimbus-sys` names no search path either, and the link reports the library missing.
  let Some(directory) = env::var_os("STEAMAUDIO_LIB_DIR") else {
    return;
  };

  let source: PathBuf = PathBuf::from(directory).join(library);
  let out: PathBuf = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR for a build script"));
  let target: PathBuf = out.join(library);

  println!("cargo::rerun-if-changed={}", source.display());
  // A staged copy deleted by hand runs the script again.
  println!("cargo::rerun-if-changed={}", target.display());

  if !source.is_file() {
    return;
  }

  stage(&source, &target);

  println!("cargo::rustc-link-search=native={}", out.display());
}

/// Copies `source` over `target` unless the copy already matches it in size and modification time, then gives the copy
/// the source's time: Cargo reruns a script whose watched file is newer than its last run, so a copy stamped during the
/// run would rerun it on every build.
fn stage(source: &Path, target: &Path) {
  let source_metadata: Metadata =
    fs::metadata(source).unwrap_or_else(|error| panic!("{} cannot be read: {error}", source.display()));
  let is_staged: bool = fs::metadata(target).is_ok_and(|staged| {
    staged.len() == source_metadata.len() && staged.modified().ok() == source_metadata.modified().ok()
  });

  if is_staged {
    return;
  }

  fs::copy(source, target)
    .unwrap_or_else(|error| panic!("{} is not staged at {}: {error}", source.display(), target.display()));

  if let Ok(modified) = source_metadata.modified() {
    File::options()
      .write(true)
      .open(target)
      .and_then(|file| file.set_modified(modified))
      .unwrap_or_else(|error| panic!("{} keeps no modification time: {error}", target.display()));
  }
}
