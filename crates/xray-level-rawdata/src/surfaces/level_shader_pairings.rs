use xray_editable_object::EditableObjectFile;
use xrf_collections::HashMap;

/// Counts of how often an object library's surfaces pair each engine shader with each compiler shader.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LevelShaderPairings {
  /// Number of surfaces by engine shader, then by compiler shader, both lowercased.
  counts: HashMap<String, HashMap<String, usize>>,
}

impl LevelShaderPairings {
  /// Counts every surface of `object`.
  pub fn add_object(&mut self, object: &EditableObjectFile) {
    for surface in object.surfaces.as_deref().unwrap_or_default() {
      self.add(&surface.shader, &surface.compiler_shader);
    }
  }

  /// Counts one surface with the shaders `engine` and `compiler`.
  pub fn add(&mut self, engine: &str, compiler: &str) {
    *self
      .counts
      .entry(engine.to_lowercase())
      .or_default()
      .entry(compiler.to_lowercase())
      .or_default() += 1;
  }

  /// Returns the number of surfaces that pair `engine` with `compiler`.
  pub fn get(&self, engine: &str, compiler: &str) -> usize {
    self
      .counts
      .get(&engine.to_lowercase())
      .and_then(|compilers| compilers.get(&compiler.to_lowercase()))
      .copied()
      .unwrap_or(0)
  }
}
