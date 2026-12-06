use xrf_error::XrfResult;

/// Where a pipeline cache reads its WGSL from: a module by name, its imports resolved, with any overrides of the
/// shipped modules composed in.
pub trait ShaderSource {
  /// The module's whole source, overrides composed in.
  ///
  /// # Errors
  ///
  /// Returns an error for a module, or an import of it, the source does not have.
  fn compose(&self, module: &str) -> XrfResult<String>;

  /// The overridden modules `module` composes from, itself included; empty when its whole source is the shipped one.
  fn list_overrides(&self, _module: &str) -> Vec<String> {
    Vec::new()
  }

  /// The module's whole source as shipped, every override left out.
  ///
  /// # Errors
  ///
  /// Returns an error for a module, or an import of it, the source does not have.
  fn compose_shipped(&self, module: &str) -> XrfResult<String> {
    self.compose(module)
  }
}
