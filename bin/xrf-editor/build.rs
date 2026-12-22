#![expect(
  unsafe_code,
  reason = "edition 2024 makes `env::set_var` unsafe, and the build script sets `TAURI_CONFIG` on its one thread"
)]

use std::path::{Path, PathBuf};
use std::{env, fs, io};

// Each plugin crate's command domains, which the inline plugins and their permissions are declared from: the macro
// alone, as the build script compiles none of the crates.
#[macro_use]
#[path = "crates/xrf-editor-core/src/ipc/domains.rs"]
mod core_domains;
#[macro_use]
#[path = "crates/xrf-editor-render/src/ipc/domains.rs"]
mod render_domains;
#[macro_use]
#[path = "crates/xrf-editor-audio/src/ipc/domains.rs"]
mod audio_domains;
#[macro_use]
#[path = "crates/xrf-editor-archives/src/ipc/domains.rs"]
mod archives_domains;
#[macro_use]
#[path = "crates/xrf-editor-configs/src/ipc/domains.rs"]
mod configs_domains;
#[macro_use]
#[path = "crates/xrf-editor-dialogs/src/ipc/domains.rs"]
mod dialogs_domains;
#[macro_use]
#[path = "crates/xrf-editor-externs/src/ipc/domains.rs"]
mod externs_domains;
#[macro_use]
#[path = "crates/xrf-editor-gamedata/src/ipc/domains.rs"]
mod gamedata_domains;
#[macro_use]
#[path = "crates/xrf-editor-items/src/ipc/domains.rs"]
mod items_domains;
#[macro_use]
#[path = "crates/xrf-editor-levels/src/ipc/domains.rs"]
mod levels_domains;
#[macro_use]
#[path = "crates/xrf-editor-spawn/src/ipc/domains.rs"]
mod spawn_domains;
#[macro_use]
#[path = "crates/xrf-editor-sprite-equipment/src/ipc/domains.rs"]
mod sprite_equipment_domains;
#[macro_use]
#[path = "crates/xrf-editor-system/src/ipc/domains.rs"]
mod system_domains;
#[macro_use]
#[path = "crates/xrf-editor-textures/src/ipc/domains.rs"]
mod textures_domains;
#[macro_use]
#[path = "crates/xrf-editor-translations/src/ipc/domains.rs"]
mod translations_domains;
#[macro_use]
#[path = "crates/xrf-editor-visuals/src/ipc/domains.rs"]
mod visuals_domains;

#[path = "src/ipc/registry/build.rs"]
mod registry;

use tauri_build::{Attributes, WindowsAttributes};
use xrf_build_info::{BuildInfoEmitter, BuildKind};

fn main() {
  BuildInfoEmitter::emit(&list_sources());

  clear_stale_inline_plugin_permissions().expect("failed to clear stale inline-plugin permissions");

  keep_delay_loads();
  link_steam_audio_weakly();
  link_dlss_runtime();
  add_dlss_resources();

  tauri_build::try_build(registry::configure(
    Attributes::new()
      .codegen(tauri_build::CodegenContext::new())
      .windows_attributes(resolve_windows_attributes()),
  ))
  .expect("failed to run tauri-build");
}

/// What the editor is built from in its package, without `gen`, which Tauri writes as it builds, and, for a build that
/// embeds the page rather than load it from the dev server, the page's packages without what an install or a build of
/// theirs writes.
fn list_sources() -> Vec<PathBuf> {
  let mut sources: Vec<PathBuf> = [
    "Cargo.toml",
    "README.md",
    "build.rs",
    "capabilities",
    "crates",
    "icons",
    "src",
    "tauri.conf.json",
    "tauri.dlss.conf.json",
    "tauri.macos.conf.json",
    "tauri.windows.conf.json",
  ]
  .map(PathBuf::from)
  .to_vec();

  if tauri_build::is_dev() {
    return sources;
  }

  sources.push(PathBuf::from("../../pnpm-lock.yaml"));

  // A file beside the packages, such as one a file manager leaves, is none of them.
  for package in list_directory("../../packages")
    .into_iter()
    .filter(|path| path.is_dir())
  {
    sources.extend(
      list_directory(package)
        .into_iter()
        .filter(|path| !path.ends_with("node_modules") && !path.ends_with("target")),
    );
  }

  sources
}

fn list_directory(directory: impl AsRef<Path>) -> Vec<PathBuf> {
  fs::read_dir(directory)
    .and_then(|entries| entries.map(|entry| entry.map(|entry| entry.path())).collect())
    .expect("the page's packages are readable")
}

/// The executable's own icon, which Explorer and shortcuts show, carries the build kind in its core colour.
fn resolve_windows_attributes() -> WindowsAttributes {
  let attributes: WindowsAttributes = WindowsAttributes::new();

  match BuildKind::from_recorded(env::var("XRF_BUILD_KIND").ok().as_deref()) {
    BuildKind::Optimized => attributes,
    BuildKind::Development => attributes.window_icon_path("icons/development/icon.ico"),
    BuildKind::Local => attributes.window_icon_path("icons/local/icon.ico"),
  }
}

/// Adds whichever delay-loads of `.cargo/config.toml` the build flags lack, so the editor starts without Steam Audio or
/// Media Foundation: Cargo drops that table's flags whenever `RUSTFLAGS` is set.
fn keep_delay_loads() {
  const DELAY_LOADS: [&str; 4] = ["phonon.dll", "mfplat.dll", "mfreadwrite.dll", "mf.dll"];

  if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
    return;
  }

  let flags: String = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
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

  println!("cargo::rustc-link-arg-bins=/IGNORE:4199");
}

/// Links Steam Audio weakly on macOS, so the editor starts and plays dry without it. Only this link carries the
/// library's search path, which the linker needs even for weak libraries.
fn link_steam_audio_weakly() {
  if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
    println!("cargo::rustc-link-arg=-Wl,-weak-lphonon");
  }
}

/// Tauri links the C runtime's vcruntime statically, and NGX's library imports `wcsstr` from the DLL one: the linker
/// binds an import only to a definition already in the link, so libvcruntime's is pulled in, and the notes that each of
/// its imports is bound to a static definition are expected.
fn link_dlss_runtime() {
  let is_msvc: bool = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");

  if is_msvc && env::var_os("CARGO_FEATURE_DLSS").is_some() {
    println!("cargo::rustc-link-arg-bins=/INCLUDE:wcsstr");
    println!("cargo::rustc-link-arg-bins=/IGNORE:4217");
  }
}

/// Adds DLSS runtime libraries to the install's `bin/` on Windows DLSS builds, merging `tauri.dlss.conf.json` unless
/// the Tauri CLI already merged a configuration. Other targets skip it: they ship no DLSS.
fn add_dlss_resources() {
  let is_windows: bool = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");

  if !is_windows || env::var_os("CARGO_FEATURE_DLSS").is_none() || env::var_os("TAURI_CONFIG").is_some() {
    return;
  }

  let config: String = fs::read_to_string("tauri.dlss.conf.json").expect("tauri.dlss.conf.json is readable");

  // SAFETY: the build script runs on one thread, and tauri-build reads the variable after this.
  unsafe { env::set_var("TAURI_CONFIG", config) };
}

// Tauri overwrites current command permissions but does not remove files for commands deleted from inline plugins.
fn clear_stale_inline_plugin_permissions() -> io::Result<()> {
  let out_dir: PathBuf = env::var_os("OUT_DIR")
    .map(PathBuf::from)
    .ok_or_else(|| io::Error::other("Cargo did not provide OUT_DIR"))?;
  let plugins_directory: PathBuf = out_dir.join("plugins");

  match fs::remove_dir_all(&plugins_directory) {
    Ok(()) => Ok(()),
    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
    Err(error) => Err(io::Error::new(
      error.kind(),
      format!("Failed to remove {}: {error}", plugins_directory.display()),
    )),
  }
}
