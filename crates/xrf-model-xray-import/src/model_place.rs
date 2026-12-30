use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

/// Names that imported files and what is in them take from their X-Ray source.
pub(crate) struct ModelPlace;

impl ModelPlace {
  /// Tool a file names as its writer. It holds no version, so a new version of the tool alone changes no file.
  pub(crate) const GENERATOR: &'static str = "xrf-model-xray-import";

  /// Extensions of the sources.
  const SOURCE_EXTENSIONS: [&'static str; 2] = [".ogf", ".omf"];
  /// What the names of X-Ray's banks end with, from the end on, and a clip's name can do without.
  const BANK_ENDINGS: [&'static str; 2] = ["_animation", "_hud"];

  /// Returns the place of the file written for a source, which is the source's with the glTF extension.
  ///
  /// # Errors
  ///
  /// Returns an error when the path without its extension is no path.
  pub(crate) fn name_glb(source: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    Self::name_group(source, None)
  }

  /// Returns the place of one `group` of a source's clips, in a directory named after the source, or that of
  /// [`Self::name_glb`] for all of them.
  ///
  /// # Errors
  ///
  /// Returns an error when the names make no path.
  pub(crate) fn name_group(source: &XrayLogicalPath, group: Option<&str>) -> XrfResult<XrayLogicalPath> {
    let place: &str = Self::strip_extension(source.as_str());

    XrayLogicalPath::new(&match group {
      Some(group) => format!("{place}\\{group}.glb"),
      None => format!("{place}.glb"),
    })
  }

  /// Returns the place of the definitions of the file at `glb`, beside it.
  ///
  /// # Errors
  ///
  /// Returns an error when the path without its extension is no path.
  pub(crate) fn name_definitions(glb: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    XrayLogicalPath::new(&format!("{}.ltx", Self::strip_extension(glb.as_str())))
  }

  /// Returns the place of the user data of the model at `glb`, beside it.
  ///
  /// # Errors
  ///
  /// Returns an error when the path without its extension is no path.
  pub(crate) fn name_user_data(glb: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    XrayLogicalPath::new(&format!("{}.user_data.ini", Self::strip_extension(glb.as_str())))
  }

  /// Returns the start of the names of a source's clips. Many sources name their clips alike, and an editor that has
  /// two open renames the second.
  pub(crate) fn name_prefix(source: &XrayLogicalPath) -> String {
    let mut name: &str = Self::get_stem(source);

    for ending in Self::BANK_ENDINGS {
      name = name.strip_suffix(ending).filter(|it| !it.is_empty()).unwrap_or(name);
    }

    format!("{name}_")
  }

  /// Returns the name of a file without its extension.
  pub(crate) fn get_stem(path: &XrayLogicalPath) -> &str {
    Self::strip_extension(path.file_name())
  }

  /// Returns a path without the extension of a source or a written file.
  pub(crate) fn strip_extension(path: &str) -> &str {
    Self::SOURCE_EXTENSIONS
      .iter()
      .chain(&[".glb"])
      .find_map(|it| path.strip_suffix(it))
      .unwrap_or(path)
  }
}
