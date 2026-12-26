/// File of a renderer shader module, for exporting embedded modules and reading overrides.
pub struct RenderShaderFile;

impl RenderShaderFile {
  /// Extension of a module's file.
  pub const EXTENSION: &'static str = "wgsl";

  /// Returns the relative file path of module `name`, whose parts are separated by `/`.
  pub fn get_path(name: &str) -> String {
    format!("{name}.{}", Self::EXTENSION)
  }
}
