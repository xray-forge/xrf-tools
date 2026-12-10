use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_vfs::XrayLogicalPath;

use crate::equipment::{EquipmentSprite, EquipmentSpritePackOptions};

/// Where a section's icon is read from: a file named for the section beside the others, or wherever its
/// `$inventory_icon_path` says.
///
/// A path of its own is below one of three roots, two of them named by a leading marker, so an icon can be authored
/// against the game data or against an extension without either knowing where the other was installed.
pub(crate) struct EquipmentIconPath;

impl EquipmentIconPath {
  /// Leading token of a path below the game data.
  const GAMEDATA_MARKER: &'static str = "~";

  /// Leading token of a path below the extensions, which sit beside the config.
  const EXTENSION_MARKER: &'static str = "#";

  const RESOURCES_DIRECTORY: &'static str = "resources";

  const TEXTURES_DIRECTORY: &'static str = "textures";

  const EXTENSIONS_DIRECTORY: &'static str = "extensions";

  /// The file a section's icon is read from; only a custom path is not looked for first.
  ///
  /// # Errors
  ///
  /// Returns an error when the section name is no file name, or when its custom path cannot be resolved.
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

  /// The file an `$inventory_icon_path` names: a texture unless a marker names another root.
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

    // Through a logical path, so the engine's separators never leak into host I/O.
    Ok(root.join(XrayLogicalPath::new(path)?.to_host_relative_path()))
  }

  /// The game data the run was given, or the resources beside the engine the config belongs to.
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

  /// The path a marker leads, which must follow the marker's separator.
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

  /// The directory the config was read from, which an icon path without a gamedata root resolves against.
  fn get_config_directory<'a>(options: &'a EquipmentSpritePackOptions, custom: &str) -> XrfResult<&'a Path> {
    options.ltx.directory.as_deref().ok_or_else(|| {
      XrfError::invalid(format!(
        "Icon path '{custom}' is relative to the config, which was not read from a directory"
      ))
    })
  }
}
