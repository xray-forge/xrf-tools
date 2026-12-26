use xrf_error::XrfResult;

/// Source of a pipeline cache's WGSL: modules by name with their imports resolved, with or without overrides of the
/// shipped ones.
pub trait ShaderSource {
  /// Composes a module's whole source, overrides included.
  ///
  /// # Errors
  ///
  /// Returns an error when the source lacks the module or one of its imports.
  fn compose(&self, module: &str) -> XrfResult<String>;

  /// Returns the overridden modules `module` composes from, itself included; empty when its source is all shipped.
  fn list_overrides(&self, _module: &str) -> Vec<String> {
    Vec::new()
  }

  /// Composes a module's whole source as shipped, without overrides.
  ///
  /// # Errors
  ///
  /// Returns an error when the source lacks the module or one of its imports.
  fn compose_shipped(&self, module: &str) -> XrfResult<String> {
    self.compose(module)
  }
}
