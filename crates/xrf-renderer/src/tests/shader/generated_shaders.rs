use std::path::PathBuf;

use xrf_renderer_core::GeneratedShaderFile;
use xrf_testing::SnapshotFile;

use crate::shader::generated_shaders::list_generated_shaders;

/// Each generated module is what its Rust declarations write, held as a snapshot: a stale one fails this until it is
/// rewritten.
#[test]
fn keeps_every_generated_module_as_its_snapshot() {
  let shaders: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("shaders");

  SnapshotFile::keep_all(
    list_generated_shaders()
      .expect("the passes sharing a module agree on its bindings")
      .into_iter()
      .map(|(name, wgsl)| SnapshotFile::new(shaders.join(format!("{name}.wgsl")), GeneratedShaderFile::format(&wgsl))),
  );
}
