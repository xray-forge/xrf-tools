use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_editor_core::TauriResult;
use xrf_vfs::XrayAsset;

use crate::describe::TextureFiles;
use crate::edit::TextureSaveTarget;

/// Files an edit of one texture writes, with the stamps the editor read.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureEditTargets {
  /// `.thm` to write, which may not exist yet.
  pub descriptor: TextureSaveTarget,
  /// `.dds` to replace when its content changes.
  pub texture: TextureSaveTarget,
}

impl TextureEditTargets {
  /// Returns the files an edit of `texture` writes, or `None` for a texture without a file on disk.
  ///
  /// # Errors
  ///
  /// Returns an error when either path is not Unicode, or exists and its metadata cannot be read.
  pub(crate) fn of(texture: &XrayAsset, descriptor: Option<&XrayAsset>) -> TauriResult<Option<Self>> {
    let Some(files) = Self::locate(texture, descriptor) else {
      return Ok(None);
    };

    Ok(Some(Self::of_paths(&files.descriptor, &files.texture)?))
  }

  /// Stamps the two files at the given paths.
  ///
  /// # Errors
  ///
  /// Returns an error when either path is not Unicode, or exists and its metadata cannot be read.
  pub(crate) fn of_paths(descriptor: &Path, texture: &Path) -> TauriResult<Self> {
    Ok(Self {
      descriptor: TextureSaveTarget::of_path(descriptor)?,
      texture: TextureSaveTarget::of_path(texture)?,
    })
  }

  /// Locates the two files on disk an edit of `texture` writes, or `None` for an archived texture.
  ///
  /// A located descriptor is used where it lies, so one a root override placed elsewhere is rewritten there, not
  /// created again beside the texture.
  pub(crate) fn locate(texture: &XrayAsset, descriptor: Option<&XrayAsset>) -> Option<TextureFiles> {
    let texture: PathBuf = texture.to_physical_path()?;

    Some(TextureFiles {
      descriptor: descriptor
        .and_then(XrayAsset::to_physical_path)
        .unwrap_or_else(|| TextureFiles::of(&texture).descriptor),
      texture,
    })
  }
}
