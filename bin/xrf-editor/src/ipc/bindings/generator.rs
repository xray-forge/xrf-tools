//! Runs `xrf-ipc-typescript` over this application's command surfaces and sets the output directory.
//!
//! Both entry points are tests, since only a test build links the Specta builders. `export_typescript_bindings` writes
//! the mirrors and is ignored by default, so only `cargo make generate-typescript` runs it.
//! `verify_typescript_bindings` is an ordinary test of the committed mirrors.

use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_ipc_typescript::{IpcBindingsGenerator, MirrorImports, SurfaceDrift};

use crate::ipc::bindings::command_surfaces::command_surfaces;

/// Generator whose modules import one another, and the runtime beside them, through the package's `#/*` mapping.
const GENERATOR: IpcBindingsGenerator = IpcBindingsGenerator::new(MirrorImports::new("#"));

/// Returns the directory of the mirrors the frontend compiles: the sources of the `@xrf/ipc` package, beside its
/// runtime.
fn bindings_output_path() -> PathBuf {
  PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packages/xrf-ipc/src")
}

/// Rewrites the committed mirrors in place.
#[test]
#[ignore = "rewrites the committed mirrors; run through `cargo make generate-typescript-bindings`"]
fn export_typescript_bindings() -> XrfResult {
  GENERATOR.generate(&bindings_output_path(), &command_surfaces::<tauri::Wry>())
}

/// Fails only when the committed mirrors no longer match the Rust sources.
#[test]
fn verify_typescript_bindings() -> XrfResult {
  let drift: SurfaceDrift = GENERATOR.verify(&bindings_output_path(), &command_surfaces::<tauri::Wry>())?;

  assert!(!drift.is_breaking(), "{}", drift.describe());

  Ok(())
}
