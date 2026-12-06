use std::collections::BTreeMap;

use xrf_error::XrfResult;
use xrf_renderer::EmbeddedShaders;
use xrf_vfs::XraySearch;

/// The renderer's shader sources a game tree holds, shipped or overriding: each module's file under `shaders\xrf`,
/// mirroring the embedded names (`EmbeddedShaders`), read through the tree as any game file is, archives included.
pub struct ShaderOverrides;

impl ShaderOverrides {
  /// Folder of the shader sources under the tree's `gamedata`.
  pub const DIRECTORY: &'static str = "shaders\\xrf";

  /// Reads every module's file `search` finds, by module name, for `RenderCommand::ShaderOverrides`; the renderer
  /// leaves out those the same as its embedded modules. A file that is not UTF-8 is warned of and left out.
  ///
  /// # Errors
  ///
  /// Returns an error when a file found cannot be read.
  pub fn read(search: &XraySearch) -> XrfResult<BTreeMap<String, String>> {
    let mut overrides: BTreeMap<String, String> = BTreeMap::new();

    for (name, _) in EmbeddedShaders::list() {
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

  /// The tree path of module `name`'s file.
  pub fn get_path(name: &str) -> String {
    format!(
      "{}\\{}.{}",
      Self::DIRECTORY,
      name.replace('/', "\\"),
      EmbeddedShaders::EXTENSION
    )
  }
}
