use std::path::PathBuf;

use xrf_renderer_core::GeneratedShaderFile;
use xrf_testing::SnapshotFile;

use crate::tests::shader::generated_shader_list::list_generated_shaders;

/// A stale module fails this until its snapshot is rewritten.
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
