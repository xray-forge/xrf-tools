use xrf_error::XrfResult;
use xrf_gltf::GltfFormat;
use xrf_model_definition::{ModelName, ModelSchemas};
use xrf_vfs::XrayLogicalPath;

/// Names that imported files and what is in them take from their X-Ray source.
pub(crate) struct ModelPlace;

impl ModelPlace {
  /// Tool a file names as its writer. It holds no version, so a new version of the tool alone changes no file.
  pub(crate) const GENERATOR: &'static str = "xrf-model-xray-import";

  /// Directory of every X-Ray model and motion bank.
  pub(crate) const XRAY_DIRECTORY: &'static str = "meshes\\";
  /// Extensions of the sources and of the written files.
  const EXTENSIONS: [&'static str; 4] = [".ogf", ".omf", ".glb", ".gltf"];
  /// What the names of X-Ray's banks end with, from the end on, and a clip's name can do without.
  const BANK_ENDINGS: [&'static str; 2] = ["_animation", "_hud"];

  /// Returns the place of the file written for a source: the source's with the extension of `format`, below
  /// [`ModelName::DIRECTORY`] in place of X-Ray's directory. One beside a level stays there.
  ///
  /// # Errors
  ///
  /// Returns an error when the path without its extension is no path.
  pub(crate) fn name_gltf(source: &XrayLogicalPath, format: GltfFormat) -> XrfResult<XrayLogicalPath> {
    Self::name_group(source, None, format)
  }

  /// Returns the place of one `group` of a source's clips, in a directory named after the source, or that of
  /// [`Self::name_gltf`] for all of them.
  ///
  /// # Errors
  ///
  /// Returns an error when the names make no path.
  pub(crate) fn name_group(
    source: &XrayLogicalPath,
    group: Option<&str>,
    format: GltfFormat,
  ) -> XrfResult<XrayLogicalPath> {
    let place: String = Self::replace_directory(Self::strip_extension(source.as_str()));
    let extension: &str = format.get_extension();

    XrayLogicalPath::new(&match group {
      Some(group) => format!("{place}\\{group}.{extension}"),
      None => format!("{place}.{extension}"),
    })
  }

  /// Returns the place of a file that tells of the one at `gltf`: in the same directories below those of definitions,
  /// with `ending` in place of the extension.
  ///
  /// # Errors
  ///
  /// Returns an error when the names make no path.
  pub(crate) fn name_definitions(gltf: &XrayLogicalPath, ending: &str) -> XrfResult<XrayLogicalPath> {
    let place: &str = gltf.strip_prefix(ModelName::DIRECTORY)?.unwrap_or(gltf.as_str());
    let place: &str = Self::strip_extension(place);

    XrayLogicalPath::new(&format!("{}\\{place}.{ending}", ModelSchemas::DIRECTORY))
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

  /// Returns `place` below the directory of our models when it is below X-Ray's.
  pub(crate) fn replace_directory(place: &str) -> String {
    match place.strip_prefix(Self::XRAY_DIRECTORY) {
      Some(below) => format!("{}\\{below}", ModelName::DIRECTORY),
      None => String::from(place),
    }
  }

  /// Returns the name of a file without its extension.
  pub(crate) fn get_stem(path: &XrayLogicalPath) -> &str {
    Self::strip_extension(path.file_name())
  }

  /// Returns a path without the extension of a source or a written file.
  pub(crate) fn strip_extension(path: &str) -> &str {
    Self::EXTENSIONS
      .iter()
      .find_map(|it| path.strip_suffix(it))
      .unwrap_or(path)
  }
}
