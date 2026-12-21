/// The file a shader module of the renderer is kept as: what the renderer writes its embedded modules to, and what a
/// host reads an override from.
pub struct RenderShaderFile;

impl RenderShaderFile {
  /// Extension of a module's file.
  pub const EXTENSION: &'static str = "wgsl";

  /// The file of module `name` within its directory, its parts parted by `/` as the name's are.
  pub fn get_path(name: &str) -> String {
    format!("{name}.{}", Self::EXTENSION)
  }
}
