use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_renderer_contract::RenderShaderFile;
use xrf_vfs::XraySearch;

/// Renderer shader sources of a game tree, shipped or overriding.
///
/// Each module's file lies under `shaders\xrf` at the path of its name (`RenderShaderFile`). It is read like any game
/// file, archives included.
pub struct ShaderOverrides;

impl ShaderOverrides {
  /// Directory of the shader sources in the tree's `gamedata`.
  pub const DIRECTORY: &'static str = "shaders\\xrf";

  /// Reads the files found for the embedded modules in `names`, by module name, for `RenderCommand::ShaderOverrides`.
  ///
  /// The renderer leaves out files that match its embedded modules. A file that is not UTF-8 is skipped with a warning.
  ///
  /// # Errors
  ///
  /// Returns an error when a file that was found cannot be read.
  pub fn read<'a>(
    search: &XraySearch,
    names: impl IntoIterator<Item = &'a str>,
  ) -> XrfResult<BTreeMap<String, String>> {
    let mut overrides: BTreeMap<String, String> = BTreeMap::new();

    for name in names {
      let path: String = Self::get_path(name);

      if search.find(&path)?.is_none() {
        continue;
      }

      match String::from_utf8(search.read(&path)?) {
        Ok(source) => {
          overrides.insert(name.to_string(), source);
        }
        Err(_) => log::warn!("The shader override '{path}' is not UTF-8 text, so it is left out"),
      }
    }

    Ok(overrides)
  }

  /// Returns the tree path of the file for module `name`.
  pub fn get_path(name: &str) -> String {
    format!(
      "{}\\{}",
      Self::DIRECTORY,
      RenderShaderFile::get_path(name).replace('/', "\\")
    )
  }
}
