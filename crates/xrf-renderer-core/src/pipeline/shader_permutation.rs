/// Permutation of a shader, declared as a struct with `#[derive(ShaderPermutation)]`; each field is a WGSL `override`
/// constant named in upper case.
///
/// A permutation switches code, never bindings. A variant that binds differently is another pass parameter struct.
pub trait ShaderPermutation {
  /// Returns the pipeline constants of this permutation, by name.
  fn list_constants(&self) -> Vec<(&'static str, f64)>;

  /// Returns `override name: type;` for each field, for the shader to declare.
  fn get_wgsl_overrides() -> String;
}

/// Permutation of a shader that has none.
impl ShaderPermutation for () {
  fn list_constants(&self) -> Vec<(&'static str, f64)> {
    Vec::new()
  }

  fn get_wgsl_overrides() -> String {
    String::new()
  }
}
