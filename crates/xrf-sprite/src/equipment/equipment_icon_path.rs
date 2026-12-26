use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_vfs::XrayLogicalPath;

use crate::equipment::{EquipmentSprite, EquipmentSpritePackOptions};

/// Path of the file a section's icon is read from: one named for the section, or its `$inventory_icon_path`.
///
/// A custom path is a texture path, or starts with a marker that puts it below the game data or the extensions.
pub(crate) struct EquipmentIconPath;

impl EquipmentIconPath {
  /// Leading token of a path below the game data.
  const GAMEDATA_MARKER: &'static str = "~";

  /// Leading token of a path below the extensions, which sit beside the config.
  const EXTENSION_MARKER: &'static str = "#";

  const RESOURCES_DIRECTORY: &'static str = "resources";

  const TEXTURES_DIRECTORY: &'static str = "textures";

  const EXTENSIONS_DIRECTORY: &'static str = "extensions";

  /// Returns the file a section's icon is read from: its custom path, else its PNG where that exists, else its DDS.
  ///
  /// # Errors
  ///
  /// Returns an error when the section name is not a file name, or its custom path cannot be resolved.
  pub(crate) fn resolve(options: &EquipmentSpritePackOptions, sprite: &EquipmentSprite) -> XrfResult<PathBuf> {
    if let Some(custom) = sprite.custom_icon.as_deref() {
      return Self::resolve_custom(options, custom);
    }

    let png: PathBuf = options.source.join(sprite.to_host_file_name(XrayExtension::Png)?);

    if png.exists() {
      Ok(png)
    } else {
      Ok(options.source.join(sprite.to_host_file_name(XrayExtension::Dds)?))
    }
  }

  /// Resolves an `$inventory_icon_path`: a texture unless a marker names another root.
  fn resolve_custom(options: &EquipmentSpritePackOptions, custom: &str) -> XrfResult<PathBuf> {
    let (root, path): (PathBuf, &str) = if custom.starts_with(Self::GAMEDATA_MARKER) {
      (
        Self::find_gamedata(options, custom)?,
        Self::strip_marker(custom, Self::GAMEDATA_MARKER)?,
      )
    } else if custom.starts_with(Self::EXTENSION_MARKER) {
      (
        Self::get_config_directory(options, custom)?
          .join("..")
          .join(Self::EXTENSIONS_DIRECTORY),
        Self::strip_marker(custom, Self::EXTENSION_MARKER)?,
      )
    } else {
      (
        Self::find_gamedata(options, custom)?.join(Self::TEXTURES_DIRECTORY),
        custom,
      )
    };

    // Goes through a logical path, so the engine's separators never reach host I/O.
    Ok(root.join(XrayLogicalPath::new(path)?.to_host_relative_path()))
  }

  /// Returns the run's game data root, or the resources beside the engine the config belongs to.
  fn find_gamedata(options: &EquipmentSpritePackOptions, custom: &str) -> XrfResult<PathBuf> {
    match &options.gamedata {
      Some(gamedata) => Ok(gamedata.clone()),
      None => Ok(
        Self::get_config_directory(options, custom)?
          .join("..")
          .join("..")
          .join(Self::RESOURCES_DIRECTORY),
      ),
    }
  }

  /// Returns the path after a marker and its required separator.
  fn strip_marker<'a>(custom: &'a str, marker: &str) -> XrfResult<&'a str> {
    custom
      .strip_prefix(marker)
      .and_then(|path| path.strip_prefix('\\'))
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "Icon path '{custom}' names its root without the '{marker}\\' that has to start it"
        ))
      })
  }

  /// Returns the directory the config was read from, against which a path resolves when no gamedata root is given.
  fn get_config_directory<'a>(options: &'a EquipmentSpritePackOptions, custom: &str) -> XrfResult<&'a Path> {
    options.ltx.directory.as_deref().ok_or_else(|| {
      XrfError::invalid(format!(
        "Icon path '{custom}' is relative to the config, which was not read from a directory"
      ))
    })
  }
}
